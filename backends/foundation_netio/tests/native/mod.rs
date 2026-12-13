mod readiness_tests;
#[cfg(unix)]
mod unix_read_timeout_tests;

#[cfg(all(target_os = "linux", target_env = "gnu", target_feature = "crt-static"))]
mod static_gnu_dns;
