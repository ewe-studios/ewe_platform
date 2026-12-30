//! Executable specification for Story 12 Feature 01: Cron holiday calendars, exclusion dates,
//! and active date windows.
//!
//! Structure:
//! - [`CronCalendarProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryCronCalendarDriver`] adapts [`MemoryPromiseStore`] via [`PromiseFixture`].
//! - [`CronCalendarDsl`] owns aliases, defaults, step ordering, and all assertions.
//! - [`CronCalendarSpec`] runs all feature scenarios matching `01-cron-calendars-and-windows.md`.

use super::valtron;
use crate::infra::fixtures::promise_fixture::PromiseFixture;
use crate::infra::helpers::promise_signer::TestActorSigner;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    CalendarDate, CanonicalSigningPayload, CreateScheduleOutcome, CreateScheduleRequest, DateRange,
    HolidayCalendar, HolidayPolicy, HolidayRule, MisfirePolicy, ObservedRule, OverlapPolicy,
    PromiseConfig, PromisePayload, PromiseStore, PromiseStoreError, Schedule, ScheduleId,
    SignedRequest, TickSchedulesReport,
};
use serde_json::json;
use std::collections::BTreeMap;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

const ONE_MINUTE_MS: u64 = 60_000;
const DEFAULT_ACTION: &str = "calendar_action";
const DEFAULT_VERSION: &str = "1.0.0";

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Named actor roles available in cron calendar scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActorRole {
    Requester,
}

/// Protocol boundary for cron holiday calendar schedule operations.
trait CronCalendarProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn advance_ms(&self, delta_ms: u64);
    fn configure(&mut self, config: PromiseConfig);

    fn create_schedule(
        &self,
        actor: ActorRole,
        req: CreateScheduleRequest,
    ) -> BoxFuture<'_, Result<CreateScheduleOutcome, PromiseStoreError>>;

    fn get_schedule_by_id(
        &self,
        id: ScheduleId,
    ) -> BoxFuture<'_, Result<Option<Schedule>, PromiseStoreError>>;

    fn tick_schedules(&self) -> BoxFuture<'_, Result<TickSchedulesReport, PromiseStoreError>>;
}

/// In-memory driver backed by [`PromiseFixture`].
struct MemoryCronCalendarDriver {
    fixture: PromiseFixture,
}

impl Default for MemoryCronCalendarDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryCronCalendarDriver {
    fn new() -> Self {
        Self {
            fixture: PromiseFixture::new(),
        }
    }

    fn signer(&self, role: ActorRole) -> &TestActorSigner {
        match role {
            ActorRole::Requester => &self.fixture.requester,
        }
    }

    fn sign<P: CanonicalSigningPayload>(&self, role: ActorRole, payload: P) -> SignedRequest<P> {
        SignedRequest::sign(self.signer(role), payload).expect("test signing succeeds")
    }
}

impl CronCalendarProtocol for MemoryCronCalendarDriver {
    fn now_ms(&self) -> u64 {
        self.fixture.now_ms()
    }

    fn advance_ms(&self, delta_ms: u64) {
        self.fixture.advance_ms(delta_ms);
    }

    fn configure(&mut self, config: PromiseConfig) {
        self.fixture = PromiseFixture::with_config(config);
    }

    fn create_schedule(
        &self,
        actor: ActorRole,
        req: CreateScheduleRequest,
    ) -> BoxFuture<'_, Result<CreateScheduleOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.create_schedule(signed).await })
    }

    fn get_schedule_by_id(
        &self,
        id: ScheduleId,
    ) -> BoxFuture<'_, Result<Option<Schedule>, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.get_schedule_by_id(id).await })
    }

    fn tick_schedules(&self) -> BoxFuture<'_, Result<TickSchedulesReport, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.tick_schedules().await })
    }
}

/// Converts a UTC `(year, month, day, hour, minute, second)` tuple to unix milliseconds.
fn utc_ms(year: i64, month: i64, day: i64, hour: i64, min: i64, sec: i64) -> u64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = month;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let total_secs = days * 86_400 + hour * 3_600 + min * 60 + sec;
    u64::try_from(total_secs * 1_000).expect("positive unix timestamp")
}

/// Reusable Domain-Specific Language (DSL) owning aliases, defaults, and assertions.
struct CronCalendarDsl<'a, D: CronCalendarProtocol> {
    driver: &'a mut D,
    aliases: CachedAlias<SysRng>,
    schedules: BTreeMap<String, Schedule>,
    outcomes: Vec<Result<CreateScheduleOutcome, PromiseStoreError>>,
    tick_reports: Vec<TickSchedulesReport>,
    signing_samples: Vec<Vec<u8>>,
}

impl<'a, D: CronCalendarProtocol> CronCalendarDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
            schedules: BTreeMap::new(),
            outcomes: Vec::new(),
            tick_reports: Vec::new(),
            signing_samples: Vec::new(),
        }
    }

    fn resolve(&self, alias: &str) -> String {
        self.aliases
            .identity(alias)
            .name()
            .replace(['.', ':', ' '], "_")
            .to_ascii_lowercase()
    }

    fn make_req(
        unique_name: String,
        cron: &str,
        timezone: &str,
        misfire_policy: MisfirePolicy,
        calendar: Option<HolidayCalendar>,
        holiday_policy: HolidayPolicy,
    ) -> CreateScheduleRequest {
        CreateScheduleRequest {
            unique_name,
            cron: cron.to_owned(),
            timezone: timezone.to_owned(),
            action_name: String::from(DEFAULT_ACTION),
            version: String::from(DEFAULT_VERSION),
            data: PromisePayload::json(json!({"source": "calendar_spec"})),
            metadata: BTreeMap::new(),
            promise_timeout_ms: 5 * ONE_MINUTE_MS,
            overlap_policy: OverlapPolicy::Allow,
            misfire_policy,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            calendar,
            holiday_policy,
        }
    }

    // ---- GIVEN steps ----

    fn given_default_store(&mut self) {
        self.driver.configure(PromiseConfig::default());
    }

    fn given_store_with_config(&mut self, config: PromiseConfig) {
        self.driver.configure(config);
    }

    fn given_clock_at_utc(
        &mut self,
        year: i64,
        month: i64,
        day: i64,
        hour: i64,
        min: i64,
        sec: i64,
    ) {
        let target = utc_ms(year, month, day, hour, min, sec);
        let now = self.driver.now_ms();
        assert!(
            target >= now,
            "target clock {target} must be >= current clock {now}"
        );
        self.driver.advance_ms(target - now);
    }

    async fn given_calendar_schedule(
        &mut self,
        alias: &str,
        cron: &str,
        timezone: &str,
        misfire_policy: MisfirePolicy,
        calendar: Option<HolidayCalendar>,
        holiday_policy: HolidayPolicy,
    ) {
        let req = Self::make_req(
            self.resolve(alias),
            cron,
            timezone,
            misfire_policy,
            calendar,
            holiday_policy,
        );
        let outcome = self
            .driver
            .create_schedule(ActorRole::Requester, req)
            .await
            .expect("create calendar schedule");
        assert!(outcome.is_created());
        self.schedules
            .insert(alias.to_owned(), outcome.into_schedule());
    }

    // ---- WHEN steps ----

    async fn when_replaying_payroll_schedule_with_matching_and_mismatched_calendars(
        &mut self,
        alias: &str,
    ) {
        let name = self.resolve(alias);
        let matching = Self::make_req(
            name.clone(),
            "0 9 1 * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(HolidayCalendar::us_federal()),
            HolidayPolicy::ShiftNextBusinessDay,
        );
        self.outcomes.push(
            self.driver
                .create_schedule(ActorRole::Requester, matching)
                .await,
        );

        let wrong_policy = Self::make_req(
            name.clone(),
            "0 9 1 * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(HolidayCalendar::us_federal()),
            HolidayPolicy::Skip,
        );
        self.outcomes.push(
            self.driver
                .create_schedule(ActorRole::Requester, wrong_policy)
                .await,
        );

        let wrong_calendar = Self::make_req(
            name.clone(),
            "0 9 1 * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(HolidayCalendar::uk_bank()),
            HolidayPolicy::ShiftNextBusinessDay,
        );
        self.outcomes.push(
            self.driver
                .create_schedule(ActorRole::Requester, wrong_calendar)
                .await,
        );

        let missing_calendar = Self::make_req(
            name,
            "0 9 1 * *",
            "UTC",
            MisfirePolicy::FireOnce,
            None,
            HolidayPolicy::ShiftNextBusinessDay,
        );
        self.outcomes.push(
            self.driver
                .create_schedule(ActorRole::Requester, missing_calendar)
                .await,
        );
    }

    async fn when_clock_advances_to_utc_and_ticks(
        &mut self,
        year: i64,
        month: i64,
        day: i64,
        hour: i64,
        min: i64,
        sec: i64,
    ) {
        let target = utc_ms(year, month, day, hour, min, sec);
        let now = self.driver.now_ms();
        assert!(target >= now, "target {target} must be >= now {now}");
        self.driver.advance_ms(target - now);
        let report = self
            .driver
            .tick_schedules()
            .await
            .expect("tick_schedules succeeds");
        self.tick_reports.push(report);
    }

    #[allow(clippy::too_many_lines)]
    async fn when_submitting_invalid_and_oversized_calendar_schedules(&mut self) {
        // 1. Invalid calendar date (February 30).
        let invalid_cal = HolidayCalendar {
            name: String::from("bad_date"),
            rules: vec![HolidayRule::ExactDate(CalendarDate {
                year: 2026,
                month: 2,
                day: 30,
            })],
            active_windows: Vec::new(),
            exclude_weekends: false,
        };
        self.outcomes.push(
            self.driver
                .create_schedule(
                    ActorRole::Requester,
                    Self::make_req(
                        self.resolve("bad_date"),
                        "0 9 * * *",
                        "UTC",
                        MisfirePolicy::FireOnce,
                        Some(invalid_cal),
                        HolidayPolicy::Skip,
                    ),
                )
                .await,
        );

        // 2. Too many rules (3 > max_calendar_rules=2).
        let too_many_rules = HolidayCalendar::new("many_rules")
            .with_rule(HolidayRule::ExactDate(
                CalendarDate::parse("2026-01-01").expect("d1"),
            ))
            .with_rule(HolidayRule::ExactDate(
                CalendarDate::parse("2026-01-02").expect("d2"),
            ))
            .with_rule(HolidayRule::ExactDate(
                CalendarDate::parse("2026-01-03").expect("d3"),
            ));
        self.outcomes.push(
            self.driver
                .create_schedule(
                    ActorRole::Requester,
                    Self::make_req(
                        self.resolve("many_rules"),
                        "0 9 * * *",
                        "UTC",
                        MisfirePolicy::FireOnce,
                        Some(too_many_rules),
                        HolidayPolicy::Skip,
                    ),
                )
                .await,
        );

        // 3. Too many active windows (2 > max_calendar_active_windows=1).
        let too_many_windows = HolidayCalendar::new("many_windows")
            .with_active_window(
                DateRange::new(
                    CalendarDate::parse("2026-06-01").expect("w1s"),
                    CalendarDate::parse("2026-06-02").expect("w1e"),
                )
                .expect("w1"),
            )
            .with_active_window(
                DateRange::new(
                    CalendarDate::parse("2026-06-10").expect("w2s"),
                    CalendarDate::parse("2026-06-11").expect("w2e"),
                )
                .expect("w2"),
            );
        self.outcomes.push(
            self.driver
                .create_schedule(
                    ActorRole::Requester,
                    Self::make_req(
                        self.resolve("many_windows"),
                        "0 9 * * *",
                        "UTC",
                        MisfirePolicy::FireOnce,
                        Some(too_many_windows),
                        HolidayPolicy::Skip,
                    ),
                )
                .await,
        );

        // 4. Oversized JSON (> max_calendar_json_bytes=128).
        let huge_name = "x".repeat(200);
        let oversized_json = HolidayCalendar::new(huge_name);
        self.outcomes.push(
            self.driver
                .create_schedule(
                    ActorRole::Requester,
                    Self::make_req(
                        self.resolve("oversized_json"),
                        "0 9 * * *",
                        "UTC",
                        MisfirePolicy::FireOnce,
                        Some(oversized_json),
                        HolidayPolicy::Skip,
                    ),
                )
                .await,
        );

        // 5. Expired active window (no matching fire time within max_calendar_search_days).
        let expired = HolidayCalendar::new("expired").with_active_window(
            DateRange::new(
                CalendarDate::parse("2025-01-01").expect("es"),
                CalendarDate::parse("2025-12-31").expect("ee"),
            )
            .expect("ew"),
        );
        self.outcomes.push(
            self.driver
                .create_schedule(
                    ActorRole::Requester,
                    Self::make_req(
                        self.resolve("expired_window"),
                        "0 9 * * *",
                        "UTC",
                        MisfirePolicy::FireOnce,
                        Some(expired),
                        HolidayPolicy::Skip,
                    ),
                )
                .await,
        );
    }

    fn when_computing_canonical_signing_bytes_across_calendar_variants(&mut self) {
        let base_cal = HolidayCalendar::new("ops")
            .with_rule(HolidayRule::FixedDate {
                month: 7,
                day: 4,
                observed: ObservedRule::NearestWeekday,
            })
            .with_rule(HolidayRule::ExactDate(
                CalendarDate::parse("2026-12-26").expect("d"),
            ))
            .with_exclude_weekends(true);

        let reordered_cal = HolidayCalendar::new("ops")
            .with_rule(HolidayRule::ExactDate(
                CalendarDate::parse("2026-12-26").expect("d"),
            ))
            .with_rule(HolidayRule::FixedDate {
                month: 7,
                day: 4,
                observed: ObservedRule::NearestWeekday,
            })
            .with_exclude_weekends(true);

        let req_a = Self::make_req(
            String::from("sign_sched"),
            "0 9 * * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(base_cal.clone()),
            HolidayPolicy::Skip,
        );
        let req_a_dup = req_a.clone();
        let req_reordered = Self::make_req(
            String::from("sign_sched"),
            "0 9 * * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(reordered_cal),
            HolidayPolicy::Skip,
        );
        let req_shift_next = Self::make_req(
            String::from("sign_sched"),
            "0 9 * * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(base_cal),
            HolidayPolicy::ShiftNextBusinessDay,
        );
        let req_no_cal = Self::make_req(
            String::from("sign_sched"),
            "0 9 * * *",
            "UTC",
            MisfirePolicy::FireOnce,
            None,
            HolidayPolicy::Skip,
        );

        self.signing_samples = vec![
            req_a.signing_bytes(),
            req_a_dup.signing_bytes(),
            req_reordered.signing_bytes(),
            req_shift_next.signing_bytes(),
            req_no_cal.signing_bytes(),
        ];
    }

    // ---- THEN / AND steps ----

    fn then_idempotent_replay_succeeded_and_mismatches_returned_parameter_conflict(&self) {
        assert_eq!(self.outcomes.len(), 4);
        assert!(matches!(
            self.outcomes[0],
            Ok(CreateScheduleOutcome::Existing(_))
        ));
        assert!(matches!(
            self.outcomes[1],
            Err(PromiseStoreError::ParameterConflict)
        ));
        assert!(matches!(
            self.outcomes[2],
            Err(PromiseStoreError::ParameterConflict)
        ));
        assert!(matches!(
            self.outcomes[3],
            Err(PromiseStoreError::ParameterConflict)
        ));
    }

    #[allow(clippy::too_many_arguments)]
    fn then_initial_next_run_at_equals_utc(
        &self,
        alias: &str,
        year: i64,
        month: i64,
        day: i64,
        hour: i64,
        min: i64,
        sec: i64,
    ) {
        let sched = self.schedules.get(alias).expect("schedule recorded");
        assert_eq!(
            sched.next_run_at,
            Some(utc_ms(year, month, day, hour, min, sec))
        );
    }

    async fn then_schedule_next_run_at_is_utc(
        &self,
        alias: &str,
        expected: Option<(i64, i64, i64, i64, i64, i64)>,
    ) {
        let id = self.schedules.get(alias).expect("schedule recorded").id;
        let current = self
            .driver
            .get_schedule_by_id(id)
            .await
            .expect("get_schedule_by_id")
            .expect("schedule exists");
        let expected_ms = expected.map(|(y, m, d, h, min, s)| utc_ms(y, m, d, h, min, s));
        assert_eq!(current.next_run_at, expected_ms);
    }

    fn and_tick_fired_count(&self, tick_index: usize, expected_count: usize) {
        let report = &self.tick_reports[tick_index];
        assert_eq!(report.fired_promise_ids.len(), expected_count);
    }

    fn then_invalid_and_oversized_calendars_were_rejected(&self) {
        assert_eq!(self.outcomes.len(), 5);
        assert!(matches!(
            self.outcomes[0],
            Err(PromiseStoreError::InvalidSchedule { .. })
        ));
        assert!(matches!(
            self.outcomes[1],
            Err(PromiseStoreError::LimitExceeded)
        ));
        assert!(matches!(
            self.outcomes[2],
            Err(PromiseStoreError::LimitExceeded)
        ));
        assert!(matches!(
            self.outcomes[3],
            Err(PromiseStoreError::LimitExceeded)
        ));
        assert!(matches!(
            self.outcomes[4],
            Err(PromiseStoreError::InvalidSchedule { .. })
        ));
    }

    fn then_signing_bytes_are_deterministic_and_distinct_per_variant(&self) {
        assert_eq!(self.signing_samples.len(), 5);
        assert_eq!(self.signing_samples[0], self.signing_samples[1]);
        assert_ne!(self.signing_samples[0], self.signing_samples[2]);
        assert_ne!(self.signing_samples[0], self.signing_samples[3]);
        assert_ne!(self.signing_samples[0], self.signing_samples[4]);
    }
}

struct CronCalendarFixture<D: CronCalendarProtocol> {
    driver: D,
}

impl<D: Default + CronCalendarProtocol> AsyncFixture for CronCalendarFixture<D> {
    type ProtocolDriver = D;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            driver: D::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut D {
        &mut self.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

struct CronCalendarSpec<'a, D: CronCalendarProtocol> {
    dsl: CronCalendarDsl<'a, D>,
}

impl<'a, D: CronCalendarProtocol> Deref for CronCalendarSpec<'a, D> {
    type Target = CronCalendarDsl<'a, D>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<D: CronCalendarProtocol> DerefMut for CronCalendarSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

#[specification(tests = cron_calendar_cases, async_fixture)]
impl<'a, D> CronCalendarSpec<'a, D>
where
    D: CronCalendarProtocol,
{
    pub(crate) fn new(fixture: &'a mut CronCalendarFixture<D>) -> Self {
        Self {
            dsl: CronCalendarDsl::new(&mut fixture.driver),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn idempotent_create_schedule_rejects_mismatched_calendar_or_holiday_policy(
        &mut self,
    ) {
        self.given_default_store();
        self.given_clock_at_utc(2025, 12, 15, 0, 0, 0);
        self.given_calendar_schedule(
            "payroll_run",
            "0 9 1 * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(HolidayCalendar::us_federal()),
            HolidayPolicy::ShiftNextBusinessDay,
        )
        .await;
        self.when_replaying_payroll_schedule_with_matching_and_mismatched_calendars("payroll_run")
            .await;
        self.then_idempotent_replay_succeeded_and_mismatches_returned_parameter_conflict();
    }

    #[scenario]
    #[valtron::test]
    pub async fn calendar_schedule_skips_us_federal_holidays_and_weekends_in_new_york_tz(
        &mut self,
    ) {
        self.given_default_store();
        self.given_clock_at_utc(2026, 7, 2, 14, 0, 0);
        self.given_calendar_schedule(
            "ny_daily",
            "0 9 * * *",
            "America/New_York",
            MisfirePolicy::FireOnce,
            Some(HolidayCalendar::us_federal()),
            HolidayPolicy::Skip,
        )
        .await;
        self.then_initial_next_run_at_equals_utc("ny_daily", 2026, 7, 6, 13, 0, 0);
        self.when_clock_advances_to_utc_and_ticks(2026, 7, 6, 13, 0, 0)
            .await;
        self.and_tick_fired_count(0, 1);
        self.then_schedule_next_run_at_is_utc("ny_daily", Some((2026, 7, 7, 13, 0, 0)))
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn shift_next_and_shift_previous_business_day_policies_fire_on_shifted_dates(
        &mut self,
    ) {
        self.given_default_store();
        self.given_clock_at_utc(2025, 12, 30, 9, 0, 0);
        self.given_calendar_schedule(
            "shift_next",
            "0 9 1 * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(HolidayCalendar::us_federal()),
            HolidayPolicy::ShiftNextBusinessDay,
        )
        .await;
        self.given_calendar_schedule(
            "shift_prev",
            "0 9 1 * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(HolidayCalendar::us_federal()),
            HolidayPolicy::ShiftPreviousBusinessDay,
        )
        .await;
        self.then_initial_next_run_at_equals_utc("shift_next", 2026, 1, 2, 9, 0, 0);
        self.then_initial_next_run_at_equals_utc("shift_prev", 2025, 12, 31, 9, 0, 0);
        self.when_clock_advances_to_utc_and_ticks(2025, 12, 31, 9, 0, 0)
            .await;
        self.and_tick_fired_count(0, 1);
        self.then_schedule_next_run_at_is_utc("shift_prev", Some((2026, 1, 30, 9, 0, 0)))
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn active_window_completion_clears_next_run_at_cleanly_during_tick_schedules(
        &mut self,
    ) {
        self.given_default_store();
        self.given_clock_at_utc(2026, 6, 1, 8, 0, 0);
        let cal = HolidayCalendar::new("two_day_window").with_active_window(
            DateRange::new(
                CalendarDate::parse("2026-06-01").expect("start"),
                CalendarDate::parse("2026-06-02").expect("end"),
            )
            .expect("window"),
        );
        self.given_calendar_schedule(
            "windowed",
            "0 9 * * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(cal),
            HolidayPolicy::Skip,
        )
        .await;
        self.when_clock_advances_to_utc_and_ticks(2026, 6, 1, 9, 0, 0)
            .await;
        self.and_tick_fired_count(0, 1);
        self.then_schedule_next_run_at_is_utc("windowed", Some((2026, 6, 2, 9, 0, 0)))
            .await;
        self.when_clock_advances_to_utc_and_ticks(2026, 6, 2, 9, 0, 0)
            .await;
        self.and_tick_fired_count(1, 1);
        self.then_schedule_next_run_at_is_utc("windowed", None)
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn misfire_fire_once_handles_ended_active_window_without_error(&mut self) {
        self.given_default_store();
        self.given_clock_at_utc(2026, 6, 1, 8, 0, 0);
        let cal = HolidayCalendar::new("misfire_window").with_active_window(
            DateRange::new(
                CalendarDate::parse("2026-06-01").expect("start"),
                CalendarDate::parse("2026-06-02").expect("end"),
            )
            .expect("window"),
        );
        self.given_calendar_schedule(
            "misfire_win",
            "0 9 * * *",
            "UTC",
            MisfirePolicy::FireOnce,
            Some(cal),
            HolidayPolicy::Skip,
        )
        .await;
        self.when_clock_advances_to_utc_and_ticks(2026, 6, 5, 9, 0, 0)
            .await;
        self.and_tick_fired_count(0, 1);
        self.then_schedule_next_run_at_is_utc("misfire_win", None)
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn calendar_validation_and_config_limits_reject_invalid_or_oversized_calendars(
        &mut self,
    ) {
        self.given_store_with_config(
            PromiseConfig::default()
                .with_max_calendar_rules(2)
                .with_max_calendar_active_windows(1)
                .with_max_calendar_json_bytes(200)
                .with_max_calendar_search_days(30),
        );
        self.given_clock_at_utc(2026, 6, 1, 8, 0, 0);
        self.when_submitting_invalid_and_oversized_calendar_schedules()
            .await;
        self.then_invalid_and_oversized_calendars_were_rejected();
    }

    #[scenario]
    #[valtron::test]
    #[allow(clippy::unused_async)]
    pub async fn canonical_signing_payload_commits_to_calendar_and_holiday_policy(&mut self) {
        self.given_default_store();
        self.when_computing_canonical_signing_bytes_across_calendar_variants();
        self.then_signing_bytes_are_deterministic_and_distinct_per_variant();
    }
}

type MemoryCronCalendarFixture = CronCalendarFixture<MemoryCronCalendarDriver>;
cron_calendar_cases!(memory, MemoryCronCalendarFixture);
