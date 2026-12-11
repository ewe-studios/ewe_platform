$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSVersion.Major -ne 5 -or $PSVersionTable.PSVersion.Minor -ne 1) {
    throw 'This fixture requires Windows PowerShell 5.1.'
}
Import-Module (Join-Path $PSScriptRoot '../images/windows/guest/PlatformImages.psm1') -Force

$version = Get-NativeVersionLine -FilePath cmd.exe -ArgumentList @('/C', 'echo information 1>&2&echo version-one')
if ($version -ne 'version-one') { throw "Unexpected version output: $version" }
$version = Get-NativeVersionLine -FilePath cmd.exe -ArgumentList @('/C', '1>&2 echo version-on-stderr')
if ($version -ne 'version-on-stderr') { throw "Unexpected stderr version output: $version" }
try {
    Get-NativeVersionLine -FilePath cmd.exe -ArgumentList @('/C', 'echo probe-failed 1>&2&exit 17')
    throw 'The version probe accepted a nonzero exit code.'
} catch {
    if ($_.Exception.Message -notmatch 'exit code 17: probe-failed') { throw }
}

# Put two executables with the same name on PATH. The first supplies the version.
$root = Join-Path ([System.IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
$first = Join-Path $root 'first'
$second = Join-Path $root 'second'
$originalPath = $env:PATH
try {
    New-Item -ItemType Directory -Path $first, $second | Out-Null
    Copy-Item "$env:SystemRoot\System32\cmd.exe" (Join-Path $first 'version-probe.exe')
    Copy-Item "$env:SystemRoot\System32\where.exe" (Join-Path $second 'version-probe.exe')
    $env:PATH = "$first;$second;$originalPath"
    $version = Get-NativeVersionLine -FilePath version-probe.exe -ArgumentList @('/C', 'echo first-match')
    if ($version -ne 'first-match') { throw "Unexpected version from duplicate paths: $version" }
} finally {
    $env:PATH = $originalPath
    Remove-Item -Recurse -Force $root
}
Write-Host 'Windows PowerShell 5.1 version probe checks passed.'
