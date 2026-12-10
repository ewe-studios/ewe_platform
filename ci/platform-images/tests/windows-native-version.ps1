$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSVersion.Major -ne 5 -or $PSVersionTable.PSVersion.Minor -ne 1) {
    throw 'This fixture requires Windows PowerShell 5.1.'
}
Import-Module (Join-Path $PSScriptRoot '../images/windows/guest/PlatformImages.psm1') -Force

$version = Get-NativeVersionLine -FilePath cmd.exe -ArgumentList @('/C', 'echo information 1>&2&echo version-one')
if ($version -ne 'version-one') { throw "Unexpected version output: $version" }
$version = Get-NativeVersionLine -FilePath cmd.exe -ArgumentList @('/C', 'echo version-on-stderr 1>&2')
if ($version -ne 'version-on-stderr') { throw "Unexpected stderr version output: $version" }
try {
    Get-NativeVersionLine -FilePath cmd.exe -ArgumentList @('/C', 'echo probe-failed 1>&2&exit 17')
    throw 'The version probe accepted a nonzero exit code.'
} catch {
    if ($_.Exception.Message -notmatch 'exit code 17: probe-failed') { throw }
}
Write-Host 'Windows PowerShell 5.1 version probe checks passed.'
