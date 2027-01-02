//! Production example for `foundation_jsonschema` schema derivation,
//! compile-time `ConstSchema`, `Validatable::validate_value`, and multi-draft
//! JavaScript Object Notation (JSON) Schema emission.
//!
//! Run with:
//! `cargo run -p foundation_jsonschema --example validatable_const_schema`

use std::collections::BTreeMap;

use foundation_jsonschema::{
    to_failure, ConstProperty, ConstSchema, Draft, JsonSchema, Validatable,
};
use foundation_macros::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Target compute region for a deployment rollout.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Region {
    /// United States East region.
    UsEast,
    /// European Union West region.
    EuWest,
    /// Asia Pacific Northeast region.
    ApNortheast,
}

/// Deployment trigger source encoded as an internally tagged union.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TriggerSource {
    /// Triggered by a Git commit push.
    GitPush {
        /// Git branch name.
        branch: String,
        /// Full 40-character commit hash.
        commit_sha: String,
    },
    /// Triggered by a scheduled cron job.
    Schedule {
        /// Standard five-field cron expression.
        cron_expression: String,
    },
    /// Triggered manually by an operator.
    Manual {
        /// Operator email address.
        operator_email: String,
    },
}

/// Resource quota limits attached to one service instance.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResourceQuota {
    /// Virtual processor count allocated to each replica.
    pub cpu_cores: u32,
    /// Memory cap in mebibytes.
    pub memory_mib: u32,
    /// Optional disk limit in gibibytes.
    pub disk_gib: Option<u32>,
}

/// Production deployment specification with nested structs, collections,
/// tagged enums, and `serde` field renames.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentSpec {
    /// Unique service identifier.
    pub service_name: String,
    /// Semantic release version.
    #[serde(rename = "releaseVersion")]
    pub version: String,
    /// Ordered list of rollout regions.
    pub regions: Vec<Region>,
    /// Environment variables passed to the service container.
    pub env_vars: BTreeMap<String, String>,
    /// Compute resource limits.
    pub quota: ResourceQuota,
    /// Event that started this rollout.
    pub trigger: TriggerSource,
}

/// Coordinate tuple schema showing Draft 2020-12 `prefixItems` versus Draft 7 `items`.
static LAT_SCHEMA: ConstSchema = ConstSchema::number()
    .with_minimum(-90.0)
    .with_maximum(90.0)
    .with_description("Latitude in decimal degrees.");
static LON_SCHEMA: ConstSchema = ConstSchema::number()
    .with_minimum(-180.0)
    .with_maximum(180.0)
    .with_description("Longitude in decimal degrees.");
static COORD_PREFIX: [ConstSchema; 2] = [LAT_SCHEMA, LON_SCHEMA];
static COORD_TUPLE_SCHEMA: ConstSchema = ConstSchema::tuple(&COORD_PREFIX)
    .with_title("GeoCoordinate")
    .with_description("Fixed latitude and longitude pair.");

static PROBE_HOST_SCHEMA: ConstSchema = ConstSchema::string().with_min_length(1);
static PROBE_PROPS: [ConstProperty; 2] = [
    ConstProperty::new("host", &PROBE_HOST_SCHEMA).with_description("Edge node host name."),
    ConstProperty::new("location", &COORD_TUPLE_SCHEMA)
        .with_description("Geographic coordinates of the edge node."),
];

/// Health probe payload validated through a compile-time `ConstSchema`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeProbe {
    /// Edge node host name.
    pub host: String,
    /// Latitude and longitude pair.
    pub location: (f64, f64),
}

impl Validatable for EdgeProbe {
    const SCHEMA: ConstSchema = ConstSchema::object()
        .with_title("EdgeProbe")
        .with_description("Edge probe heartbeat payload.")
        .with_properties(&PROBE_PROPS)
        .with_required(&["host", "location"])
        .with_additional_properties_allowed(false);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Emit Draft 2020-12 and Draft 7 schemas for the derived domain type.
    let spec_schema_2020_12 = DeploymentSpec::SCHEMA.to_value_for_draft(Draft::Draft202012);
    let spec_schema_draft7 = DeploymentSpec::SCHEMA.to_value_for_draft(Draft::Draft7);
    let derived_json_schema = DeploymentSpec::json_schema();
    assert_eq!(spec_schema_2020_12, derived_json_schema);

    println!("=== DeploymentSpec Schema (Draft 2020-12) ===");
    println!("{}", serde_json::to_string_pretty(&spec_schema_2020_12)?);

    // 2. Compare Draft 2020-12 (`prefixItems`) vs Draft 7 (`items`) for tuples.
    EdgeProbe::SCHEMA.validate_definition()?;
    let probe_2020_12 = EdgeProbe::SCHEMA.to_value_for_draft(Draft::Draft202012);
    let probe_draft7 = EdgeProbe::SCHEMA.to_value_for_draft(Draft::Draft7);
    assert!(probe_2020_12["properties"]["location"]["prefixItems"].is_array());
    assert!(probe_draft7["properties"]["location"]["items"].is_array());
    assert!(spec_schema_draft7["properties"]["serviceName"].is_object());

    println!("\n=== EdgeProbe Tuple Schema (Draft 7) ===");
    println!("{}", serde_json::to_string_pretty(&probe_draft7)?);

    // 3. Validate a real serialized DeploymentSpec through Validatable::validate_value.
    let mut env_vars = BTreeMap::new();
    env_vars.insert("RUST_LOG".to_string(), "info".to_string());
    env_vars.insert("PORT".to_string(), "8080".to_string());

    let valid_spec = DeploymentSpec {
        service_name: "billing-api".to_string(),
        version: "2.4.1".to_string(),
        regions: vec![Region::UsEast, Region::EuWest],
        env_vars,
        quota: ResourceQuota {
            cpu_cores: 4,
            memory_mib: 2048,
            disk_gib: Some(20),
        },
        trigger: TriggerSource::GitPush {
            branch: "main".to_string(),
            commit_sha: "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678".to_string(),
        },
    };

    let valid_payload = serde_json::to_value(&valid_spec)?;
    DeploymentSpec::validate_value(&valid_payload).map_err(|errs| {
        format!(
            "valid DeploymentSpec failed validation with {} errors",
            errs.len()
        )
    })?;
    println!("\nValid DeploymentSpec passed Validatable::validate_value.");

    // 4. Reject an invalid payload and print structured failure paths.
    let invalid_payload = json!({
        "serviceName": "billing-api",
        "releaseVersion": "2.4.1",
        "regions": ["us-east", "mars-central"],
        "envVars": { "RUST_LOG": 42 },
        "quota": { "cpuCores": -2, "memoryMib": 2048 },
        "trigger": { "kind": "git_push", "branch": "main" }
    });

    match DeploymentSpec::validate_value(&invalid_payload) {
        Ok(()) => return Err("invalid payload unexpectedly passed validation".into()),
        Err(errors) => {
            println!(
                "\nInvalid DeploymentSpec rejected with {} error(s):",
                errors.len()
            );
            for err in &errors {
                if let Some(failure) = to_failure(err) {
                    println!(
                        "  - instance='{}' schema='{}': {}",
                        failure.instance_path, failure.schema_path, err
                    );
                } else {
                    println!("  - {err}");
                }
            }
        }
    }

    // 5. Validate EdgeProbe tuple bounds with ConstSchema.
    let valid_probe = json!({ "host": "fra-edge-01", "location": [50.1109, 8.6821] });
    EdgeProbe::validate_value(&valid_probe)
        .map_err(|errs| format!("valid EdgeProbe failed: {}", errs.len()))?;
    println!("\nValid EdgeProbe passed ConstSchema validation.");

    Ok(())
}
