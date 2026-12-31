# Database plan for Cron holiday calendars, exclusion dates, and active windows

Feature: [01-cron-calendars-and-windows.md](../../features/01-cron-calendars-and-windows.md).
Data model plan: [01-cron-calendars-and-windows.md](../data-models/01-cron-calendars-and-windows.md).

## Storage decision

Persist `calendar_json` and `holiday_policy` on `durable_schedules` in both relational stores:
- SQLite (`backends/foundation_db/src/stores/durable_promises/sqlite/store.rs`)
- PostgreSQL (`backends/foundation_db/src/stores/durable_promises/postgres/store.rs`)

Update both `0001_setup_tables.sql` files in place. Do not add a `0002` migration file.
Enable `"serde"` explicitly on the `foundation_compact` dependency in `backends/foundation_db/Cargo.toml`.
Keep `SqlitePromiseStore` and `PostgresPromiseStore` strictly separate with zero Structured Query Language (SQL) in `backends/foundation_db/src/stores/durable_promises/shared/helpers.rs`.

## Storage and serialization

- `calendar_json`: nullable `TEXT` (SQLite) or `JSONB` (PostgreSQL) containing compact serialized `HolidayCalendar`.
- `holiday_policy`: `TEXT NOT NULL DEFAULT 'skip'` storing `"skip"`, `"shift_next_business_day"`, or `"shift_previous_business_day"`.
- Shared pure helpers in `shared/helpers.rs` (zero SQL):
  - `opt_calendar_param(calendar: Option<&HolidayCalendar>) -> Result<DataValue, PromiseStoreError>`
  - `decode_opt_calendar(raw: Option<&str>) -> Result<Option<HolidayCalendar>, PromiseStoreError>`
  - `decode_holiday_policy(raw: &str) -> Result<HolidayPolicy, PromiseStoreError>`
  - Updated `validate_schedule_request`, `matches_idempotent_schedule`, `select_misfire_slots`, and `decode_schedule_row`.

## Schema evolution

- Update `sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql` and `postgres/migrations/durable_promises_postgres/0001_setup_tables.sql` in place with the two additive columns on `durable_schedules`.

## Executable definitions and queries

### SQLite (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

Add two columns to `durable_schedules`:

```sql
    calendar_json      TEXT,
    holiday_policy     TEXT NOT NULL DEFAULT 'skip'
```

### PostgreSQL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

Add two columns to `durable_schedules`:

```sql
    calendar_json      JSONB,
    holiday_policy     TEXT NOT NULL DEFAULT 'skip'
```

### Key query semantics

- Update `create_schedule`, `get_schedule_by_id`, `get_schedule_by_name`, `list_schedules`, `resume_schedule`, and `tick_schedules` in both `sqlite/store.rs` and `postgres/store.rs` to persist, decode, and evaluate `calendar_json` and `holiday_policy`.
- In PostgreSQL `INSERT INTO durable_schedules`, cast `$24::jsonb` for `calendar_json` and pass `$25` for `holiday_policy`.

## Owner approval

- Status: Approved (migrated from Story 12 approved specification).
