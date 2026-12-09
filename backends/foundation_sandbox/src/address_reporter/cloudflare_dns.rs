use std::net::IpAddr;

use async_trait::async_trait;
use foundation_auth::{bearer_header, Secret};
use foundation_cloudflare_zones::shared::{ApiClient, ApiError};
use foundation_cloudflare_zones::zones::{
    dns_records_for_a_zone_list_dns_records_request,
    dns_records_for_a_zone_patch_dns_record_request, DnsRecordsAddressOnlyPatch,
    DnsRecordsDnsRecordPatch, DnsRecordsDnsRecordResponse, DnsRecordsForAZoneListDnsRecordsArgs,
    DnsRecordsForAZonePatchDnsRecordArgs,
};
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::PreparedRequestBuilder;

use super::{
    is_public_unicast, valid_bearer_token, valid_cloudflare_identifier, AddressFamily, Credentials,
    Destination, EffectError, Publication, ReportingDestination,
};

const CLOUDFLARE_API: &str = "https://api.cloudflare.com/client/v4";

/// Read and update an existing Cloudflare Domain Name System (DNS) address record.
///
/// The host supplies a client with transport and response limits. Configure the
/// transport with certificate validation, timeouts, and no redirects.
pub struct CloudflareDnsDestination {
    api: ApiClient,
}

impl CloudflareDnsDestination {
    /// Use the supplied Hypertext Transfer Protocol Secure (HTTPS) client.
    #[must_use]
    pub fn new(api: ApiClient) -> Self {
        Self { api }
    }

    async fn find_record(
        &self,
        record: &str,
        zone_id: &Secret,
        token: &Secret,
        family: AddressFamily,
    ) -> Result<Option<DnsRecordsDnsRecordResponse>, EffectError> {
        let args = DnsRecordsForAZoneListDnsRecordsArgs {
            zone_id: zone_id.expose().to_owned(),
            name_exact: Some(record.to_owned()),
            r#type: Some(dns_record_type(family).to_owned()),
            r#match: Some("all".to_owned()),
            // Two matches are enough to identify a record name that is not unique.
            per_page: Some("2".to_owned()),
            ..DnsRecordsForAZoneListDnsRecordsArgs::default()
        };
        let response = dns_records_for_a_zone_list_dns_records_request(
            self.api.clone(),
            &args,
            CLOUDFLARE_API,
            Some(authorization(token)),
        )
        .await
        .map_err(|error| api_error(&error))?;
        if !response.body.success {
            return Err(EffectError::Refused);
        }
        if response
            .body
            .result_info
            .as_ref()
            .and_then(|info| info.get("total_count"))
            .is_some_and(|count| !matches!(count.as_u64(), Some(0 | 1)))
        {
            return Err(EffectError::Invalid);
        }
        let mut records = response
            .body
            .result
            .ok_or(EffectError::Invalid)?
            .into_iter();
        let Some(found) = records.next() else {
            return Ok(None);
        };
        if records.next().is_some() || !matches_record(&found, record, family) {
            return Err(EffectError::Invalid);
        }
        Ok(Some(found))
    }
}

#[async_trait]
impl ReportingDestination for CloudflareDnsDestination {
    async fn read(
        &self,
        destination: &Destination,
        credentials: &Credentials,
        family: AddressFamily,
    ) -> Result<Option<Publication>, EffectError> {
        let (record, zone_id, token) = credentials_for(destination, credentials)?;
        self.find_record(record, zone_id, token, family)
            .await?
            .as_ref()
            .map(|record| publication(record, family))
            .transpose()
    }

    async fn publish(
        &self,
        destination: &Destination,
        credentials: &Credentials,
        desired: Publication,
    ) -> Result<Publication, EffectError> {
        let (record_name, zone_id, token) = credentials_for(destination, credentials)?;
        if desired.proxied || !is_public_unicast(desired.address) {
            return Err(EffectError::Invalid);
        }
        let family = match desired.address {
            IpAddr::V4(_) => AddressFamily::Ipv4,
            IpAddr::V6(_) => AddressFamily::Ipv6,
        };
        let record = self
            .find_record(record_name, zone_id, token, family)
            .await?
            .ok_or(EffectError::Missing)?;
        if publication(&record, family)? == desired {
            return Ok(desired);
        }
        let args = DnsRecordsForAZonePatchDnsRecordArgs {
            zone_id: zone_id.expose().to_owned(),
            dns_record_id: record.id,
            body: DnsRecordsDnsRecordPatch::DnsRecordsAddressOnlyPatch(
                DnsRecordsAddressOnlyPatch {
                    content: desired.address.to_string(),
                    proxied: false,
                },
            ),
        };
        let response = dns_records_for_a_zone_patch_dns_record_request(
            self.api.clone(),
            &args,
            CLOUDFLARE_API,
            Some(authorization(token)),
        )
        .await
        .map_err(|error| api_error(&error))?;
        if !response.body.success {
            return Err(EffectError::Refused);
        }
        let confirmed = response.body.result.ok_or(EffectError::Invalid)?;
        if confirmed.id != args.dns_record_id || !matches_record(&confirmed, record_name, family) {
            return Err(EffectError::Invalid);
        }
        let acknowledged = publication(&confirmed, family)?;
        if acknowledged != desired {
            return Err(EffectError::Invalid);
        }
        Ok(acknowledged)
    }
}

fn credentials_for<'a>(
    destination: &'a Destination,
    credentials: &'a Credentials,
) -> Result<(&'a str, &'a Secret, &'a Secret), EffectError> {
    let (Destination::CloudflareDns { record, .. }, Credentials::CloudflareDns { zone_id, token }) =
        (destination, credentials)
    else {
        return Err(EffectError::Invalid);
    };
    if !valid_cloudflare_identifier(zone_id.expose()) || !valid_bearer_token(token) {
        return Err(EffectError::Invalid);
    }
    Ok((record, zone_id, token))
}

fn authorization(token: &Secret) -> impl FnOnce(&mut PreparedRequestBuilder) + '_ {
    move |request| request.set_header(SimpleHeader::AUTHORIZATION, bearer_header(token))
}

fn dns_record_type(family: AddressFamily) -> &'static str {
    match family {
        AddressFamily::Ipv4 => "A",
        AddressFamily::Ipv6 => "AAAA",
    }
}

fn matches_record(record: &DnsRecordsDnsRecordResponse, name: &str, family: AddressFamily) -> bool {
    record
        .name
        .as_deref()
        .is_some_and(|value| value.eq_ignore_ascii_case(name))
        && record.r#type.as_deref() == Some(dns_record_type(family))
        && valid_cloudflare_identifier(&record.id)
}

fn publication(
    record: &DnsRecordsDnsRecordResponse,
    family: AddressFamily,
) -> Result<Publication, EffectError> {
    let address = record
        .content
        .as_deref()
        .and_then(|value| value.parse().ok())
        .filter(|&address| family.matches(address))
        .ok_or(EffectError::Invalid)?;
    let proxied = record.proxied.ok_or(EffectError::Invalid)?;
    Ok(Publication { address, proxied })
}

fn api_error(error: &ApiError) -> EffectError {
    match error {
        ApiError::HttpStatus { code: 404, .. } => EffectError::Missing,
        ApiError::HttpStatus { code: 429, .. }
        | ApiError::HttpStatus {
            code: 500..=599, ..
        }
        | ApiError::RequestSendFailed(_) => EffectError::Unavailable,
        ApiError::HttpStatus { .. } => EffectError::Refused,
        ApiError::RequestBuildFailed(_) | ApiError::ParseFailed(_) => EffectError::Invalid,
    }
}
