Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName System.Drawing

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class HelloWindowApi
{
    public delegate bool EnumWindowsCallback(IntPtr window, IntPtr state);

    [StructLayout(LayoutKind.Sequential)]
    public struct Rectangle
    {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct Point
    {
        public int X;
        public int Y;
    }

    [DllImport("user32.dll")]
    private static extern bool EnumWindows(EnumWindowsCallback callback, IntPtr state);

    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr window, out uint processId);

    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr window);

    [DllImport("user32.dll")]
    public static extern bool IsIconic(IntPtr window);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowText(IntPtr window, StringBuilder text, int maximum);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowTextLength(IntPtr window);

    [DllImport("user32.dll")]
    public static extern bool GetWindowRect(IntPtr window, out Rectangle rectangle);

    [DllImport("user32.dll")]
    public static extern bool PrintWindow(IntPtr window, IntPtr deviceContext, uint flags);

    [DllImport("user32.dll")]
    private static extern IntPtr WindowFromPoint(Point point);

    [DllImport("user32.dll")]
    private static extern IntPtr GetAncestor(IntPtr window, uint flags);

    [DllImport("user32.dll")]
    private static extern bool SetProcessDpiAwarenessContext(IntPtr context);

    [DllImport("user32.dll")]
    private static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

    public static void EnablePerMonitorDpi()
    {
        var context = new IntPtr(-4); // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
        if (!SetProcessDpiAwarenessContext(context))
            SetThreadDpiAwarenessContext(context);
    }

    public static bool OwnsScreenPoint(IntPtr window, int x, int y)
    {
        var point = new Point { X = x, Y = y };
        var foreground = WindowFromPoint(point);
        return foreground != IntPtr.Zero && GetAncestor(foreground, 2) == window;
    }

    public static IntPtr[] WindowsForProcess(uint processId)
    {
        var result = new List<IntPtr>();
        EnumWindows((window, _) =>
        {
            uint owner;
            GetWindowThreadProcessId(window, out owner);
            if (owner == processId && IsWindowVisible(window) && !IsIconic(window))
                result.Add(window);
            return true;
        }, IntPtr.Zero);
        return result.ToArray();
    }

    public static ulong Identity(IntPtr window)
    {
        return unchecked((ulong)window.ToInt64());
    }

    public static string Title(IntPtr window)
    {
        var length = GetWindowTextLength(window);
        var text = new StringBuilder(length + 1);
        GetWindowText(window, text, text.Capacity);
        return text.ToString();
    }
}
'@

function Fail([string] $Message) {
    [Console]::Error.WriteLine($Message)
    exit 1
}

function Get-Element(
    [System.Windows.Automation.AutomationElement] $Root,
    [string] $Name,
    [System.Windows.Automation.ControlType] $Role
) {
    $conditions = [System.Windows.Automation.Condition[]] @(
        [System.Windows.Automation.PropertyCondition]::new(
            [System.Windows.Automation.AutomationElement]::AutomationIdProperty,
            $Name
        ),
        [System.Windows.Automation.PropertyCondition]::new(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            $Role
        )
    )
    $condition = [System.Windows.Automation.AndCondition]::new($conditions)
    return $Root.FindFirst(
        [System.Windows.Automation.TreeScope]::Descendants,
        $condition
    )
}

function Get-ElementText([System.Windows.Automation.AutomationElement] $Element) {
    if ($null -eq $Element) { return $null }
    if ($Element.Current.IsOffscreen) { return $null }
    $name = $Element.Current.Name
    if (-not [string]::IsNullOrEmpty($name)) { return $name }
    $pattern = $null
    if ($Element.TryGetCurrentPattern(
        [System.Windows.Automation.ValuePattern]::Pattern,
        [ref] $pattern
    )) {
        $value = $pattern.Current.Value
        if (-not [string]::IsNullOrEmpty($value)) { return $value }
    }
    return $null
}

function Get-Observation(
    [IntPtr] $Handle,
    [string] $Mode,
    [string] $Previous
) {
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($Handle)
    if ($null -eq $root) { return $null }

    $identity = [HelloWindowApi]::Identity($Handle)
    if ($Mode -eq '--splash') {
        $splash = Get-Element $root 'foundation-splash' ([System.Windows.Automation.ControlType]::Image)
        $text = Get-ElementText $splash
        if ([string]::IsNullOrEmpty($text)) { return $null }
        if ($null -ne (Get-Element $root 'shared-hello' ([System.Windows.Automation.ControlType]::Text))) {
            return $null
        }
        if ($null -ne (Get-Element $root 'local-hello' ([System.Windows.Automation.ControlType]::Text))) {
            return $null
        }
        return [pscustomobject]@{ text = $text; window = [UInt64] $identity }
    }

    $remote = Get-Element $root 'shared-hello' ([System.Windows.Automation.ControlType]::Text)
    $text = Get-ElementText $remote
    if ([string]::IsNullOrEmpty($text) -or $text -eq $Previous) { return $null }

    $result = [ordered]@{ text = $text; window = [UInt64] $identity }
    if ($Mode -eq '--combined' -or $Mode -eq '--update') {
        $local = Get-Element $root 'local-hello' ([System.Windows.Automation.ControlType]::Text)
        $localText = Get-ElementText $local
        if ([string]::IsNullOrEmpty($localText)) { return $null }
        $localRect = $local.Current.BoundingRectangle
        $remoteRect = $remote.Current.BoundingRectangle
        if ($localRect.IsEmpty -or $remoteRect.IsEmpty) { return $null }
        $result.local_text = $localText
        $result.local_top = [double] $localRect.Y
        $result.server_top = [double] $remoteRect.Y
    }
    return [pscustomobject] $result
}

function Test-Color([System.Drawing.Color] $Actual, [int[]] $Expected) {
    return [Math]::Abs([int] $Actual.R - $Expected[0]) -le 24 -and
        [Math]::Abs([int] $Actual.G - $Expected[1]) -le 24 -and
        [Math]::Abs([int] $Actual.B - $Expected[2]) -le 24
}

function Capture-Window([IntPtr] $Handle) {
    $rectangle = [HelloWindowApi+Rectangle]::new()
    if (-not [HelloWindowApi]::GetWindowRect($Handle, [ref] $rectangle)) {
        throw 'Cannot read the selected window bounds.'
    }
    $width = $rectangle.Right - $rectangle.Left
    $height = $rectangle.Bottom - $rectangle.Top
    if ($width -le 0 -or $height -le 0) { throw 'The selected window has empty bounds.' }

    $bitmap = [System.Drawing.Bitmap]::new($width, $height)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.Clear([System.Drawing.Color]::Black)
        $deviceContext = $graphics.GetHdc()
        try {
            $printed = [HelloWindowApi]::PrintWindow($Handle, $deviceContext, 2)
        }
        finally {
            $graphics.ReleaseHdc($deviceContext)
        }
        if (-not $printed -or -not (Test-RenderedImage $bitmap)) {
            if (-not (Test-WindowExposed $Handle $rectangle $width $height)) {
                throw 'The selected window is covered by another window.'
            }
            $graphics.Clear([System.Drawing.Color]::Black)
            $graphics.CopyFromScreen(
                $rectangle.Left,
                $rectangle.Top,
                0,
                0,
                [System.Drawing.Size]::new($width, $height)
            )
        }

        return $bitmap
    }
    catch {
        $bitmap.Dispose()
        throw
    }
    finally {
        $graphics.Dispose()
    }
}

function Test-WindowExposed(
    [IntPtr] $Handle,
    [HelloWindowApi+Rectangle] $Rectangle,
    [int] $Width,
    [int] $Height
) {
    foreach ($column in 1..5) {
        $x = $Rectangle.Left + [int] (($Width - 1) * $column / 6)
        foreach ($row in 1..5) {
            $y = $Rectangle.Top + [int] (($Height - 1) * $row / 6)
            if (-not [HelloWindowApi]::OwnsScreenPoint($Handle, $x, $y)) {
                return $false
            }
        }
    }
    return $true
}

function Test-RenderedImage([System.Drawing.Bitmap] $Image) {
    $colors = [System.Collections.Generic.HashSet[int]]::new()
    foreach ($step in 0..4) {
        $x = [int] (($Image.Width - 1) * ($step + 1) / 6)
        $y = [int] (($Image.Height - 1) * ($step + 1) / 6)
        $xs = @($x, ($Image.Width - 1 - $x), $x)
        $ys = @($y, $y, ($Image.Height - 1 - $y))
        for ($index = 0; $index -lt 3; $index++) {
            $color = $Image.GetPixel($xs[$index], $ys[$index])
            $null = $colors.Add($color.ToArgb())
        }
    }
    return $colors.Count -ge 4
}

function Test-SplashImage([System.Drawing.Bitmap] $Image) {
    $artwork = $Image.GetPixel([int] ($Image.Width / 2), [int] ($Image.Height / 2))
    $background = $Image.GetPixel([int] ($Image.Width / 10), [int] ($Image.Height / 2))
    $green = Test-Color $background @(33, 198, 149)
    $blue = Test-Color $background @(35, 62, 124)
    return (Test-Color $artwork @(241, 97, 43)) -and ($green -or $blue)
}

try {
    [HelloWindowApi]::EnablePerMonitorDpi()
    $scriptArguments = @($args)
    if ($scriptArguments.Count -eq 0) { throw 'Expected a desktop process identifier.' }
    $ProcessId = $scriptArguments[0]
    $ObservationArguments = @($scriptArguments | Select-Object -Skip 1)

    $pidValue = 0
    if (-not [int]::TryParse($ProcessId, [ref] $pidValue) -or $pidValue -le 0) {
        throw 'Expected a positive desktop process identifier.'
    }

    $arguments = @($ObservationArguments)
    $selectedWindow = $null
    if ($arguments.Count -gt 0 -and $arguments[0] -eq '--window-id') {
        if ($arguments.Count -lt 2) { throw 'Expected a window identifier.' }
        $windowValue = [UInt64] 0
        if (-not [UInt64]::TryParse($arguments[1], [ref] $windowValue)) {
            throw 'Expected an unsigned window identifier.'
        }
        $selectedWindow = $windowValue
        $arguments = @($arguments | Select-Object -Skip 2)
    }

    $mode = ''
    $previous = $null
    $destination = $null
    if ($arguments.Count -gt 0 -and $arguments[0] -in @('--splash', '--combined', '--update')) {
        $mode = $arguments[0]
        if ($mode -eq '--update') {
            if ($arguments.Count -lt 2) { throw 'Expected the prior greeting for an update.' }
            $previous = $arguments[1]
            if ($arguments.Count -gt 2) { $destination = $arguments[2] }
            if ($arguments.Count -gt 3) { throw 'Unexpected arguments after the update capture path.' }
        }
        else {
            if ($arguments.Count -gt 1) { $destination = $arguments[1] }
            if ($arguments.Count -gt 2) { throw 'Unexpected arguments after the capture path.' }
        }
    }
    elseif ($arguments.Count -gt 0) {
        if ($arguments.Count -ne 1) { throw 'Unexpected observation arguments.' }
        $destination = $arguments[0]
    }

    $null = Get-Process -Id $pidValue -ErrorAction Stop
    $deadline = [DateTime]::UtcNow.AddSeconds(8)
    $observation = $null
    $lastError = $null
    while ([DateTime]::UtcNow -lt $deadline) {
        try { $null = Get-Process -Id $pidValue -ErrorAction Stop }
        catch { throw "Desktop process $pidValue exited before observation." }

        $matches = [System.Collections.Generic.List[object]]::new()
        try {
            foreach ($handle in [HelloWindowApi]::WindowsForProcess([uint32] $pidValue)) {
                $identity = [HelloWindowApi]::Identity($handle)
                if ($null -ne $selectedWindow -and $identity -ne $selectedWindow) { continue }
                $candidate = Get-Observation $handle $mode $previous
                if ($null -ne $candidate) {
                    $matches.Add([pscustomobject]@{ handle = $handle; observation = $candidate })
                }
            }
        }
        catch {
            $matches.Clear()
            $lastError = $_.Exception.Message
        }

        if ($matches.Count -gt 1) {
            throw 'More than one window in the desktop process matches the observation.'
        }
        if ($matches.Count -eq 1) {
            $handle = $matches[0].handle
            $candidate = $matches[0].observation
            if ($mode -eq '--splash' -or $destination) {
                $image = $null
                try {
                    $image = Capture-Window $handle
                    if (-not (Test-RenderedImage $image)) {
                        $lastError = 'The selected window capture is blank.'
                    }
                    elseif ($mode -eq '--splash' -and -not (Test-SplashImage $image)) {
                        $lastError = 'The selected window has not painted the Hello startup artwork.'
                    }
                    else {
                        if ($destination) {
                            $image.Save($destination, [System.Drawing.Imaging.ImageFormat]::Png)
                        }
                        $observation = $candidate
                    }
                }
                catch {
                    $lastError = $_.Exception.Message
                }
                finally {
                    if ($null -ne $image) { $image.Dispose() }
                }
            }
            else {
                $observation = $candidate
            }
            if ($null -ne $observation) { break }
        }
        Start-Sleep -Milliseconds 50
    }

    if ($null -eq $observation) {
        if ($lastError) { throw $lastError }
        if ($null -ne $selectedWindow) {
            throw "Window $selectedWindow in process $pidValue did not meet the observation condition."
        }
        throw "No matching desktop window in process $pidValue appeared before the deadline."
    }

    [Console]::Out.WriteLine(($observation | ConvertTo-Json -Compress -Depth 4))
}
catch {
    Fail "Cannot observe the Hello window: $($_.Exception.Message)"
}
