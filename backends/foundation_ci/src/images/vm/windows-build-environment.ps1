$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

# SSH starts before provisioning sets the build tools and paths.
$buildVariables = @(
    'CARGO_HOME', 'RUSTUP_HOME', 'LIBCLANG_PATH', 'VULKAN_SDK',
    'MISE_DATA_DIR', 'MISE_CACHE_DIR', 'MISE_VERSION_CHECK',
    'PLATFORM_IMAGES_HOME', 'PLATFORM_IMAGES_SUBMODULES_LOCK'
)
foreach ($name in $buildVariables) {
    $value = [Environment]::GetEnvironmentVariable($name, 'Machine')
    if ($null -ne $value) {
        [Environment]::SetEnvironmentVariable($name, $value, 'Process')
    }
}
$machinePath = [Environment]::GetEnvironmentVariable('Path', 'Machine')
$paths = @($machinePath -split ';') + @($env:Path -split ';')
$env:Path = ($paths | Where-Object { $_ } | Select-Object -Unique) -join ';'
