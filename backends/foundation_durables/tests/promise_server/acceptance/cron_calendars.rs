//! Executable acceptance specifications for Story 12: cron holiday calendars,
//! exclusion dates, and active date windows across `ConnectRPC` and plain HTTP/JSON.

use super::valtron;
use crate::infra::{
    ActorRole, InProcessDriver, NativeServerDriver, PlainHttpJsonDriver, PromiseTransportDriver,
};
use buffa::EnumValue;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_core::durable::promises::shared::{
    CalendarDate, CreateScheduleRequest, DateRange, HolidayCalendar, HolidayPolicy, HolidayRule,
    MisfirePolicy, OverlapPolicy, PromiseConfig, PromisePayload, PromiseStoreError, Schedule,
    ScheduleListQuery, SchedulePage, ScheduleStatus, TickSchedulesReport,
};
use foundation_durables::promises::core::codec::{
    decode_calendar_date, decode_holiday_policy, decode_observed_rule, decode_weekday,
};
use foundation_durables::promises::proto::v1;
use foundation_durables::promises::{HttpJsonResponse, PromiseServerConfig, PromiseServerError};
use std::collections::BTreeMap;

/// Converts a Coordinated Universal Time (UTC) date and time tuple to unix milliseconds.
fn utc_ms(year: i64, month: i64, day: i64, hour: i64, min: i64, sec: i64) -> u64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let total_secs = days * 86_400 + hour * 3_600 + min * 60 + sec;
    u64::try_from(total_secs * 1_000).expect("positive unix timestamp")
}

/// Builds a US Federal holiday calendar bounded to July 1 through July 6, 2026
/// with an extra exact date and exclusion range so all four rule variants round-trip.
fn us_federal_july_window_calendar() -> HolidayCalendar {
    let mut cal = HolidayCalendar::us_federal();
    cal.rules.push(HolidayRule::ExactDate(
        CalendarDate::new(2026, 7, 1).expect("valid date"),
    ));
    cal.rules.push(HolidayRule::DateRange(
        DateRange::new(
            CalendarDate::new(2026, 6, 29).expect("valid date"),
            CalendarDate::new(2026, 6, 30).expect("valid date"),
        )
        .expect("valid range"),
    ));
    cal.active_windows.push(
        DateRange::new(
            CalendarDate::new(2026, 7, 1).expect("valid date"),
            CalendarDate::new(2026, 7, 6).expect("valid date"),
        )
        .expect("valid active window"),
    );
    cal
}

/// Builds an invalid calendar whose `DateRange` has `start > end`.
fn invalid_date_range_calendar() -> HolidayCalendar {
    HolidayCalendar {
        name: String::from("broken_range"),
        rules: vec![HolidayRule::DateRange(DateRange {
            start: CalendarDate::new(2026, 8, 10).expect("valid start"),
            end: CalendarDate::new(2026, 8, 1).expect("valid end"),
        })],
        active_windows: Vec::new(),
        exclude_weekends: false,
    }
}

/// Domain-specific language (DSL) fixture for cron holiday calendar scenarios over `ConnectRPC`.
pub struct CronCalendarsDsl<D: PromiseTransportDriver> {
    driver: D,
    expected_calendar: Option<HolidayCalendar>,
    created_schedule: Option<Schedule>,
    fetched_by_id: Option<Schedule>,
    fetched_by_name: Option<Schedule>,
    listed_page: Option<SchedulePage>,
    tick_report: Option<TickSchedulesReport>,
    after_window_schedule: Option<Schedule>,
    invalid_calendar_err: Option<PromiseStoreError>,
    limit_exceeded_err: Option<PromiseStoreError>,
}

impl<D: PromiseTransportDriver> CronCalendarsDsl<D> {
    fn new(driver: D) -> Self {
        Self {
            driver,
            expected_calendar: None,
            created_schedule: None,
            fetched_by_id: None,
            fetched_by_name: None,
            listed_page: None,
            tick_report: None,
            after_window_schedule: None,
            invalid_calendar_err: None,
            limit_exceeded_err: None,
        }
    }

    fn advance_clock_to(&self, target_ms: u64) {
        let now = self.driver.harness().now_ms();
        assert!(
            target_ms >= now,
            "target_ms {target_ms} must be at or after now {now}"
        );
        self.driver.harness().advance_ms(target_ms - now);
    }

    fn given_server_at_july_2_2026_14_00_utc(&mut self) {
        self.driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
        self.advance_clock_to(utc_ms(2026, 7, 2, 14, 0, 0));
    }

    fn given_server_with_strict_calendar_rule_limit(&mut self) {
        self.driver.reconfigure(
            PromiseConfig::default().with_max_calendar_rules(2),
            PromiseServerConfig::default(),
        );
        self.advance_clock_to(utc_ms(2026, 7, 2, 14, 0, 0));
    }

    async fn when_client_creates_us_federal_window_schedule_and_ticks_past_window(&mut self) {
        let calendar = us_federal_july_window_calendar();
        self.expected_calendar = Some(calendar.clone());

        let create = self.driver.harness().sign(
            ActorRole::Requester,
            CreateScheduleRequest {
                unique_name: String::from("us_fed_daily_0900"),
                cron: String::from("0 9 * * *"),
                timezone: String::from("America/New_York"),
                action_name: String::from("payroll_batch"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("run-payroll"),
                metadata: BTreeMap::new(),
                promise_timeout_ms: 60_000,
                overlap_policy: OverlapPolicy::Skip,
                misfire_policy: MisfirePolicy::FireOnce,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                calendar: Some(calendar),
                holiday_policy: HolidayPolicy::Skip,
            },
        );
        let outcome = self
            .driver
            .create_schedule(create)
            .await
            .expect("create_schedule with us_federal calendar");
        assert!(outcome.is_created());
        let schedule = outcome.into_schedule();
        let schedule_id = schedule.id;

        self.fetched_by_id = self
            .driver
            .get_schedule_by_id(schedule_id)
            .await
            .expect("get_schedule_by_id");
        self.fetched_by_name = self
            .driver
            .get_schedule_by_name("US_FED_DAILY_0900")
            .await
            .expect("get_schedule_by_name");
        self.listed_page = Some(
            self.driver
                .list_schedules(ScheduleListQuery::default().with_status(ScheduleStatus::Active))
                .await
                .expect("list_schedules"),
        );

        let next_run_at = schedule.next_run_at.expect("initial next_run_at");
        self.advance_clock_to(next_run_at + 1_000);
        self.tick_report = Some(self.driver.tick_schedules().await.expect("tick_schedules"));
        self.after_window_schedule = self
            .driver
            .get_schedule_by_id(schedule_id)
            .await
            .expect("get_schedule_by_id after window");
        self.created_schedule = Some(schedule);
    }

    fn then_holiday_is_skipped_round_trip_is_lossless_and_window_clears_next_run_at(&self) {
        let expected_cal = self.expected_calendar.as_ref().expect("expected calendar");
        let created = self.created_schedule.as_ref().expect("created schedule");
        let expected_fire = utc_ms(2026, 7, 6, 13, 0, 0);

        assert_eq!(created.calendar.as_ref(), Some(expected_cal));
        assert_eq!(created.holiday_policy, HolidayPolicy::Skip);
        assert_eq!(
            created.next_run_at,
            Some(expected_fire),
            "Friday 2026-07-03 (observed Independence Day) and weekend must be skipped to Monday 2026-07-06 09:00 EDT"
        );
        assert_eq!(self.fetched_by_id.as_ref(), Some(created));
        assert_eq!(self.fetched_by_name.as_ref(), Some(created));

        let page = self.listed_page.as_ref().expect("listed schedules page");
        assert_eq!(page.schedules.len(), 1);
        assert_eq!(page.schedules[0].calendar.as_ref(), Some(expected_cal));
        assert_eq!(page.schedules[0].holiday_policy, HolidayPolicy::Skip);

        let report = self.tick_report.as_ref().expect("tick report");
        assert_eq!(report.fired_promise_ids.len(), 1);

        let after_window = self
            .after_window_schedule
            .as_ref()
            .expect("schedule after active window");
        assert_eq!(after_window.next_run_at, None);
        assert_eq!(after_window.calendar.as_ref(), Some(expected_cal));
        assert_eq!(after_window.holiday_policy, HolidayPolicy::Skip);
    }

    async fn when_client_submits_invalid_and_oversized_calendars(&mut self) {
        let invalid_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateScheduleRequest {
                unique_name: String::from("invalid_range_schedule"),
                cron: String::from("0 9 * * *"),
                timezone: String::from("UTC"),
                action_name: String::from("payroll_batch"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("bad-range"),
                metadata: BTreeMap::new(),
                promise_timeout_ms: 60_000,
                overlap_policy: OverlapPolicy::Skip,
                misfire_policy: MisfirePolicy::FireOnce,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                calendar: Some(invalid_date_range_calendar()),
                holiday_policy: HolidayPolicy::Skip,
            },
        );
        self.invalid_calendar_err = self.driver.create_schedule(invalid_req).await.err();

        let oversized_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateScheduleRequest {
                unique_name: String::from("oversized_rules_schedule"),
                cron: String::from("0 9 * * *"),
                timezone: String::from("UTC"),
                action_name: String::from("payroll_batch"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("too-many-rules"),
                metadata: BTreeMap::new(),
                promise_timeout_ms: 60_000,
                overlap_policy: OverlapPolicy::Skip,
                misfire_policy: MisfirePolicy::FireOnce,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                calendar: Some(HolidayCalendar::us_federal()),
                holiday_policy: HolidayPolicy::ShiftNextBusinessDay,
            },
        );
        self.limit_exceeded_err = self.driver.create_schedule(oversized_req).await.err();
    }

    fn then_invalid_calendar_returns_invalid_schedule_and_oversized_returns_limit_exceeded(&self) {
        assert!(
            matches!(
                self.invalid_calendar_err,
                Some(PromiseStoreError::InvalidSchedule { .. })
            ),
            "expected InvalidSchedule for reversed DateRange, got {:?}",
            self.invalid_calendar_err
        );
        assert_eq!(
            self.limit_exceeded_err,
            Some(PromiseStoreError::LimitExceeded)
        );
    }

    fn then_codec_enforces_strict_wire_bounds_and_unspecified_enum_rules() {
        assert_eq!(
            decode_holiday_policy(EnumValue::from(v1::HolidayPolicy::Unspecified))
                .expect("unspecified holiday policy defaults to Skip"),
            HolidayPolicy::Skip
        );
        assert!(matches!(
            decode_observed_rule(EnumValue::from(v1::ObservedRule::Unspecified)),
            Err(PromiseServerError::InvalidRequest(_))
        ));
        assert!(matches!(
            decode_weekday(EnumValue::from(v1::Weekday::Unspecified)),
            Err(PromiseServerError::InvalidRequest(_))
        ));
        assert!(matches!(
            decode_calendar_date(&v1::CalendarDate {
                year: i32::from(i16::MAX) + 1,
                month: 1,
                day: 1,
                ..Default::default()
            }),
            Err(PromiseServerError::InvalidRequest(_))
        ));
        assert!(matches!(
            decode_calendar_date(&v1::CalendarDate {
                year: 2026,
                month: i32::from(i8::MAX) + 1,
                day: 1,
                ..Default::default()
            }),
            Err(PromiseServerError::InvalidRequest(_))
        ));
    }
}

/// Async fixture for in-process `ConnectRPC` cron calendar scenarios.
pub struct InProcessCronCalendarsFixture {
    dsl: CronCalendarsDsl<InProcessDriver>,
}

impl AsyncFixture for InProcessCronCalendarsFixture {
    type ProtocolDriver = CronCalendarsDsl<InProcessDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: CronCalendarsDsl::new(InProcessDriver::default()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Async fixture for live HTTP/1.1 `ConnectRPC` cron calendar scenarios.
pub struct Http1CronCalendarsFixture {
    dsl: CronCalendarsDsl<NativeServerDriver>,
}

impl AsyncFixture for Http1CronCalendarsFixture {
    type ProtocolDriver = CronCalendarsDsl<NativeServerDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: CronCalendarsDsl::new(NativeServerDriver::http1()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for cron holiday calendars over `ConnectRPC`.
pub struct CronCalendarsSpec<'a, D: PromiseTransportDriver> {
    dsl: &'a mut CronCalendarsDsl<D>,
}

impl<D: PromiseTransportDriver> Deref for CronCalendarsSpec<'_, D> {
    type Target = CronCalendarsDsl<D>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl<D: PromiseTransportDriver> DerefMut for CronCalendarsSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = cron_calendars_cases, async_fixture)]
impl<'a, D: PromiseTransportDriver> CronCalendarsSpec<'a, D> {
    pub(crate) fn new<F>(fixture: &'a mut F) -> Self
    where
        F: AsyncFixture<ProtocolDriver = CronCalendarsDsl<D>>,
    {
        Self {
            dsl: fixture.protocol_driver(),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn us_federal_calendar_skips_holiday_round_trips_and_clears_next_run_after_window(
        &mut self,
    ) {
        self.given_server_at_july_2_2026_14_00_utc();
        self.when_client_creates_us_federal_window_schedule_and_ticks_past_window()
            .await;
        self.then_holiday_is_skipped_round_trip_is_lossless_and_window_clears_next_run_at();
    }

    #[scenario]
    #[valtron::test]
    pub async fn invalid_calendar_and_limit_violations_return_typed_errors(&mut self) {
        self.given_server_with_strict_calendar_rule_limit();
        self.when_client_submits_invalid_and_oversized_calendars()
            .await;
        self.then_invalid_calendar_returns_invalid_schedule_and_oversized_returns_limit_exceeded();
        CronCalendarsDsl::<D>::then_codec_enforces_strict_wire_bounds_and_unspecified_enum_rules();
    }
}

cron_calendars_cases!(in_process, InProcessCronCalendarsFixture);
cron_calendars_cases!(http1, Http1CronCalendarsFixture);

/// DSL fixture driving plain HTTP/JSON cron holiday calendar scenarios.
#[derive(Default)]
pub struct HttpJsonCronCalendarsDsl {
    driver: PlainHttpJsonDriver,
    expected_calendar: Option<HolidayCalendar>,
    create_resp: Option<HttpJsonResponse>,
    get_resp: Option<HttpJsonResponse>,
    list_resp: Option<HttpJsonResponse>,
    tick_resp: Option<HttpJsonResponse>,
    after_window_resp: Option<HttpJsonResponse>,
    omitted_fields_resp: Option<HttpJsonResponse>,
    invalid_calendar_resp: Option<HttpJsonResponse>,
    limit_exceeded_resp: Option<HttpJsonResponse>,
}

/// Async fixture wrapper for plain HTTP/JSON cron calendar scenarios.
pub struct PlainHttpJsonCronCalendarsFixture {
    dsl: HttpJsonCronCalendarsDsl,
}

impl AsyncFixture for PlainHttpJsonCronCalendarsFixture {
    type ProtocolDriver = HttpJsonCronCalendarsDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: HttpJsonCronCalendarsDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for plain HTTP/JSON cron holiday calendar routes.
pub struct HttpJsonCronCalendarsSpec<'a> {
    dsl: &'a mut HttpJsonCronCalendarsDsl,
}

impl Deref for HttpJsonCronCalendarsSpec<'_> {
    type Target = HttpJsonCronCalendarsDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for HttpJsonCronCalendarsSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl HttpJsonCronCalendarsDsl {
    fn advance_clock_to(&self, target_ms: u64) {
        let now = self.driver.harness().now_ms();
        assert!(target_ms >= now);
        self.driver.harness().advance_ms(target_ms - now);
    }

    fn given_router_at_july_2_2026_14_00_utc(&mut self) {
        self.driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
        self.advance_clock_to(utc_ms(2026, 7, 2, 14, 0, 0));
    }

    fn given_router_with_strict_calendar_rule_limit(&mut self) {
        self.driver.reconfigure(
            PromiseConfig::default().with_max_calendar_rules(2),
            PromiseServerConfig::default(),
        );
        self.advance_clock_to(utc_ms(2026, 7, 2, 14, 0, 0));
    }

    async fn when_client_creates_and_ticks_us_federal_schedule_over_http_json(&mut self) {
        let calendar = us_federal_july_window_calendar();
        self.expected_calendar = Some(calendar.clone());

        let create_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateScheduleRequest {
                unique_name: String::from("http_us_fed_schedule"),
                cron: String::from("0 9 * * *"),
                timezone: String::from("America/New_York"),
                action_name: String::from("http_payroll"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("payroll"),
                metadata: BTreeMap::new(),
                promise_timeout_ms: 60_000,
                overlap_policy: OverlapPolicy::Skip,
                misfire_policy: MisfirePolicy::FireOnce,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                calendar: Some(calendar),
                holiday_policy: HolidayPolicy::Skip,
            },
        );
        let body = serde_json::to_vec(&create_req).expect("serialize create_schedule");
        let create_resp = self
            .driver
            .request("POST", "/v1/schedules", None, &body)
            .await;
        assert_eq!(create_resp.status, 200);
        let created_json: serde_json::Value =
            serde_json::from_slice(&create_resp.body).expect("parse create_schedule JSON");
        let schedule_id_str = created_json["schedule"]["id"]
            .as_str()
            .expect("schedule id")
            .to_owned();
        let next_run_at = created_json["schedule"]["next_run_at"]
            .as_u64()
            .expect("next_run_at");
        self.create_resp = Some(create_resp);

        self.get_resp = Some(
            self.driver
                .request(
                    "GET",
                    &format!("/v1/schedules/{schedule_id_str}"),
                    None,
                    b"",
                )
                .await,
        );
        self.list_resp = Some(
            self.driver
                .request("GET", "/v1/schedules", Some("status=active"), b"")
                .await,
        );

        self.advance_clock_to(next_run_at + 1_000);
        self.tick_resp = Some(
            self.driver
                .request("POST", "/v1/schedules/tick", None, b"")
                .await,
        );
        self.after_window_resp = Some(
            self.driver
                .request(
                    "GET",
                    &format!("/v1/schedules/{schedule_id_str}"),
                    None,
                    b"",
                )
                .await,
        );
    }

    fn then_http_json_calendar_schedule_round_trips_and_clears_next_run_at(&self) {
        let expected_cal = self.expected_calendar.as_ref().expect("expected calendar");
        let expected_fire = utc_ms(2026, 7, 6, 13, 0, 0);

        let create_resp = self.create_resp.as_ref().expect("create response");
        assert_eq!(create_resp.status, 200);
        let create_json: serde_json::Value =
            serde_json::from_slice(&create_resp.body).expect("parse create response");
        let created_schedule: Schedule =
            serde_json::from_value(create_json["schedule"].clone()).expect("decode schedule");
        assert_eq!(created_schedule.calendar.as_ref(), Some(expected_cal));
        assert_eq!(created_schedule.holiday_policy, HolidayPolicy::Skip);
        assert_eq!(created_schedule.next_run_at, Some(expected_fire));

        let get_resp = self.get_resp.as_ref().expect("get response");
        assert_eq!(get_resp.status, 200);
        let get_json: serde_json::Value =
            serde_json::from_slice(&get_resp.body).expect("parse get response");
        let fetched_schedule: Schedule =
            serde_json::from_value(get_json["schedule"].clone()).expect("decode fetched schedule");
        assert_eq!(fetched_schedule, created_schedule);

        let list_resp = self.list_resp.as_ref().expect("list response");
        assert_eq!(list_resp.status, 200);
        let list_page: SchedulePage =
            serde_json::from_slice(&list_resp.body).expect("decode list page");
        assert_eq!(list_page.schedules.len(), 1);
        assert_eq!(list_page.schedules[0], created_schedule);

        let tick_resp = self.tick_resp.as_ref().expect("tick response");
        assert_eq!(tick_resp.status, 200);
        let tick_report: TickSchedulesReport =
            serde_json::from_slice(&tick_resp.body).expect("decode tick report");
        assert_eq!(tick_report.fired_promise_ids.len(), 1);

        let after_resp = self.after_window_resp.as_ref().expect("after window resp");
        assert_eq!(after_resp.status, 200);
        let after_json: serde_json::Value =
            serde_json::from_slice(&after_resp.body).expect("parse after window resp");
        let after_schedule: Schedule =
            serde_json::from_value(after_json["schedule"].clone()).expect("decode after schedule");
        assert_eq!(after_schedule.next_run_at, None);
    }

    async fn when_client_creates_http_json_schedule_omitting_calendar_and_policy(&mut self) {
        let signed = self.driver.harness().sign(
            ActorRole::Requester,
            CreateScheduleRequest {
                unique_name: String::from("http_default_calendar_schedule"),
                cron: String::from("0 9 * * *"),
                timezone: String::from("UTC"),
                action_name: String::from("http_default_job"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("default"),
                metadata: BTreeMap::new(),
                promise_timeout_ms: 60_000,
                overlap_policy: OverlapPolicy::Skip,
                misfire_policy: MisfirePolicy::FireOnce,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                calendar: None,
                holiday_policy: HolidayPolicy::Skip,
            },
        );
        let mut raw_value = serde_json::to_value(&signed).expect("to_value signed request");
        let payload_obj = raw_value["payload"]
            .as_object_mut()
            .expect("payload object");
        payload_obj.remove("calendar");
        payload_obj.remove("holiday_policy");
        let body = serde_json::to_vec(&raw_value).expect("serialize stripped request");
        self.omitted_fields_resp = Some(
            self.driver
                .request("POST", "/v1/schedules", None, &body)
                .await,
        );
    }

    fn then_omitted_http_json_fields_default_to_none_and_skip(&self) {
        let resp = self
            .omitted_fields_resp
            .as_ref()
            .expect("omitted fields response");
        assert_eq!(resp.status, 200);
        let parsed: serde_json::Value =
            serde_json::from_slice(&resp.body).expect("parse response JSON");
        let schedule: Schedule =
            serde_json::from_value(parsed["schedule"].clone()).expect("decode schedule");
        assert_eq!(schedule.calendar, None);
        assert_eq!(schedule.holiday_policy, HolidayPolicy::Skip);
    }

    async fn when_client_submits_invalid_and_oversized_calendars_over_http_json(&mut self) {
        let invalid_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateScheduleRequest {
                unique_name: String::from("http_invalid_range"),
                cron: String::from("0 9 * * *"),
                timezone: String::from("UTC"),
                action_name: String::from("http_payroll"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("bad"),
                metadata: BTreeMap::new(),
                promise_timeout_ms: 60_000,
                overlap_policy: OverlapPolicy::Skip,
                misfire_policy: MisfirePolicy::FireOnce,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                calendar: Some(invalid_date_range_calendar()),
                holiday_policy: HolidayPolicy::Skip,
            },
        );
        let invalid_body = serde_json::to_vec(&invalid_req).expect("serialize invalid request");
        self.invalid_calendar_resp = Some(
            self.driver
                .request("POST", "/v1/schedules", None, &invalid_body)
                .await,
        );

        let oversized_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateScheduleRequest {
                unique_name: String::from("http_oversized_rules"),
                cron: String::from("0 9 * * *"),
                timezone: String::from("UTC"),
                action_name: String::from("http_payroll"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("oversized"),
                metadata: BTreeMap::new(),
                promise_timeout_ms: 60_000,
                overlap_policy: OverlapPolicy::Skip,
                misfire_policy: MisfirePolicy::FireOnce,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                calendar: Some(HolidayCalendar::us_federal()),
                holiday_policy: HolidayPolicy::ShiftNextBusinessDay,
            },
        );
        let oversized_body =
            serde_json::to_vec(&oversized_req).expect("serialize oversized request");
        self.limit_exceeded_resp = Some(
            self.driver
                .request("POST", "/v1/schedules", None, &oversized_body)
                .await,
        );
    }

    fn then_http_json_returns_400_for_invalid_calendar_and_413_for_limit_exceeded(&self) {
        let invalid_resp = self
            .invalid_calendar_resp
            .as_ref()
            .expect("invalid calendar response");
        assert_eq!(invalid_resp.status, 400);
        let invalid_json: serde_json::Value =
            serde_json::from_slice(&invalid_resp.body).expect("parse 400 JSON");
        assert_eq!(invalid_json["code"], "invalid_argument");

        let oversized_resp = self
            .limit_exceeded_resp
            .as_ref()
            .expect("limit exceeded response");
        assert_eq!(oversized_resp.status, 413);
        let oversized_json: serde_json::Value =
            serde_json::from_slice(&oversized_resp.body).expect("parse 413 JSON");
        assert_eq!(oversized_json["code"], "limit_exceeded");
    }
}

#[specification(tests = http_json_cron_calendars_cases, async_fixture)]
impl<'a> HttpJsonCronCalendarsSpec<'a> {
    pub(crate) fn new(fixture: &'a mut PlainHttpJsonCronCalendarsFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn http_json_us_federal_calendar_skips_holiday_and_clears_next_run_after_window(
        &mut self,
    ) {
        self.given_router_at_july_2_2026_14_00_utc();
        self.when_client_creates_and_ticks_us_federal_schedule_over_http_json()
            .await;
        self.then_http_json_calendar_schedule_round_trips_and_clears_next_run_at();
    }

    #[scenario]
    #[valtron::test]
    pub async fn http_json_omitting_calendar_and_holiday_policy_defaults_to_none_and_skip(
        &mut self,
    ) {
        self.given_router_at_july_2_2026_14_00_utc();
        self.when_client_creates_http_json_schedule_omitting_calendar_and_policy()
            .await;
        self.then_omitted_http_json_fields_default_to_none_and_skip();
    }

    #[scenario]
    #[valtron::test]
    pub async fn http_json_invalid_calendar_and_limit_violations_return_error_statuses(&mut self) {
        self.given_router_with_strict_calendar_rule_limit();
        self.when_client_submits_invalid_and_oversized_calendars_over_http_json()
            .await;
        self.then_http_json_returns_400_for_invalid_calendar_and_413_for_limit_exceeded();
    }
}

http_json_cron_calendars_cases!(plain_http_json, PlainHttpJsonCronCalendarsFixture);
