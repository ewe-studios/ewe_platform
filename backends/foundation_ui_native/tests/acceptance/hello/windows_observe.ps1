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

function Get-UiTreeSummary([IntPtr] $Handle) {
    try {
        $root = [System.Windows.Automation.AutomationElement]::FromHandle($Handle)
        if ($null -eq $root) { return 'UI Automation returned no root element.' }
        # FindAll reads the full app subtree. The output below keeps only 60 entries.
        $elements = $root.FindAll(
            [System.Windows.Automation.TreeScope]::Descendants,
            [System.Windows.Automation.Condition]::TrueCondition
        )
        $summary = [System.Collections.Generic.List[string]]::new()
        foreach ($element in $elements) {
            $id = $element.Current.AutomationId
            $name = $element.Current.Name
            if ([string]::IsNullOrEmpty($id) -and [string]::IsNullOrEmpty($name)) { continue }
            $summary.Add(
                "id='$id' type=$($element.Current.ControlType.ProgrammaticName) name='$name' offscreen=$($element.Current.IsOffscreen)"
            )
            if ($summary.Count -ge 60) {
                $summary.Add('UI tree summary truncated after 60 named elements.')
                break
            }
        }
        if ($summary.Count -eq 0) { return 'UI Automation found no named descendants.' }
        return $summary -join '; '
    }
    catch {
        return "UI Automation tree query failed: $($_.Exception.Message)"
    }
}

function Get-Observation(
    [IntPtr] $Handle,
    [string] $Mode,
    [string] $Previous
) {
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($Handle)
    if ($null -eq $root) {
        $script:lastObservationIssue = 'UI Automation returned no root element for the window.'
        return $null
    }

    $identity = [HelloWindowApi]::Identity($Handle)
    if ($Mode -eq '--splash') {
        $splash = Get-Element $root 'foundation-splash' ([System.Windows.Automation.ControlType]::Image)
        $text = Get-ElementText $splash
        if ([string]::IsNullOrEmpty($text)) {
            $script:lastObservationIssue = 'Missing visible foundation-splash image text.'
            return $null
        }
        if ($null -ne (Get-Element $root 'shared-hello' ([System.Windows.Automation.ControlType]::Text))) {
            $script:lastObservationIssue = 'Hello content appeared before the splash observation.'
            return $null
        }
        if ($null -ne (Get-Element $root 'local-hello' ([System.Windows.Automation.ControlType]::Text))) {
            $script:lastObservationIssue = 'Local Hello content appeared before the splash observation.'
            return $null
        }
        return [pscustomobject]@{ text = $text; window = [UInt64] $identity }
    }

    $remote = Get-Element $root 'shared-hello' ([System.Windows.Automation.ControlType]::Text)
    $text = Get-ElementText $remote
    if ($null -eq $remote) {
        $script:lastObservationIssue = 'Missing shared-hello UI Automation element with ControlType.Text.'
        return $null
    }
    if ([string]::IsNullOrEmpty($text)) {
        $script:lastObservationIssue = 'shared-hello is present but has no visible Name or Value.'
        return $null
    }
    if ($text -eq $Previous) {
        $script:lastObservationIssue = "shared-hello still has the previous value '$Previous'."
        return $null
    }

    $result = [ordered]@{ text = $text; window = [UInt64] $identity }
    if ($Mode -eq '--combined' -or $Mode -eq '--update') {
        $local = Get-Element $root 'local-hello' ([System.Windows.Automation.ControlType]::Text)
        $localText = Get-ElementText $local
        if ($null -eq $local) {
            $script:lastObservationIssue = 'Missing local-hello UI Automation element with ControlType.Text.'
            return $null
        }
        if ([string]::IsNullOrEmpty($localText)) {
            $script:lastObservationIssue = 'local-hello is present but has no visible Name or Value.'
            return $null
        }
        $localRect = $local.Current.BoundingRectangle
        $remoteRect = $remote.Current.BoundingRectangle
        if ($localRect.IsEmpty -or $remoteRect.IsEmpty) {
            $script:lastObservationIssue = 'A Hello label has no UI Automation bounding rectangle.'
            return $null
        }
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

function Get-ImageSummary([System.Drawing.Bitmap] $Image) {
    $opaqueColors = [System.Collections.Generic.HashSet[int]]::new()
    $sample = [System.Collections.Generic.List[string]]::new()
    $minimumAlpha = 255
    $maximumAlpha = 0
    foreach ($column in 1..19) {
        $x = [int] (($Image.Width - 1) * $column / 20)
        foreach ($row in 1..19) {
            $y = [int] (($Image.Height - 1) * $row / 20)
            $color = $Image.GetPixel($x, $y)
            $minimumAlpha = [Math]::Min($minimumAlpha, [int] $color.A)
            $maximumAlpha = [Math]::Max($maximumAlpha, [int] $color.A)
            if ($color.A -ge 128) {
                $rgb = ([int] $color.R -shl 16) -bor ([int] $color.G -shl 8) -bor [int] $color.B
                $null = $opaqueColors.Add($rgb)
                if ($sample.Count -lt 12) {
                    $sample.Add("($x,$y)=#$($color.R.ToString('X2'))$($color.G.ToString('X2'))$($color.B.ToString('X2'))/$($color.A)")
                }
            }
        }
    }
    return [pscustomobject]@{
        width = $Image.Width
        height = $Image.Height
        opaque_colors = $opaqueColors.Count
        minimum_alpha = $minimumAlpha
        maximum_alpha = $maximumAlpha
        samples = $sample -join ', '
    }
}

function Test-RenderedImage([System.Drawing.Bitmap] $Image) {
    # A 19-by-19 interior grid distinguishes flat captures from two-card views.
    return (Get-ImageSummary $Image).opaque_colors -ge 2
}

function Save-DiagnosticImage(
    [System.Drawing.Bitmap] $Image,
    [string] $Destination,
    [string] $Suffix
) {
    if (-not $Destination) { return }
    $path = "$Destination.diagnostic-$Suffix.png"
    if (-not (Test-Path $path)) {
        $Image.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    }
}

function Capture-Window([IntPtr] $Handle, [string] $DiagnosticPrefix) {
    $rectangle = [HelloWindowApi+Rectangle]::new()
    if (-not [HelloWindowApi]::GetWindowRect($Handle, [ref] $rectangle)) {
        throw 'Cannot read the selected window bounds.'
    }
    $width = $rectangle.Right - $rectangle.Left
    $height = $rectangle.Bottom - $rectangle.Top
    if ($width -le 0 -or $height -le 0) { throw 'The selected window has empty bounds.' }

    # Win32 capture APIs return opaque desktop pixels and may leave ARGB alpha undefined.
    $bitmap = [System.Drawing.Bitmap]::new(
        $width,
        $height,
        [System.Drawing.Imaging.PixelFormat]::Format24bppRgb
    )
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
        $printWindowRendered = Test-RenderedImage $bitmap
        if (-not $printed -or -not $printWindowRendered) {
            if (-not (Test-WindowExposed $Handle $rectangle $width $height)) {
                Save-DiagnosticImage $bitmap $DiagnosticPrefix 'printwindow'
                $summary = Get-ImageSummary $bitmap
                throw "PrintWindow did not produce visible content and the HWND is occluded; ${width}x${height}, grid colors=$($summary.opaque_colors), alpha=$($summary.minimum_alpha)..$($summary.maximum_alpha), samples=$($summary.samples)."
            }
            $printWindowImage = [System.Drawing.Bitmap]::new($bitmap)
            try {
                $graphics.Clear([System.Drawing.Color]::Black)
                $graphics.CopyFromScreen(
                    $rectangle.Left,
                    $rectangle.Top,
                    0,
                    0,
                    [System.Drawing.Size]::new($width, $height)
                )
                if (-not (Test-RenderedImage $bitmap)) {
                    Save-DiagnosticImage $printWindowImage $DiagnosticPrefix 'printwindow'
                    Save-DiagnosticImage $bitmap $DiagnosticPrefix 'screen'
                    $printSummary = Get-ImageSummary $printWindowImage
                    $screenSummary = Get-ImageSummary $bitmap
                    throw "Both captures lack visible content. PrintWindow: ${width}x${height}, grid colors=$($printSummary.opaque_colors), alpha=$($printSummary.minimum_alpha)..$($printSummary.maximum_alpha), samples=$($printSummary.samples). CopyFromScreen: ${width}x${height}, grid colors=$($screenSummary.opaque_colors), alpha=$($screenSummary.minimum_alpha)..$($screenSummary.maximum_alpha), samples=$($screenSummary.samples)."
                }
            }
            finally {
                $printWindowImage.Dispose()
            }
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

    $desktopProcess = Get-Process -Id $pidValue -ErrorAction Stop
    $processSessionId = $desktopProcess.SessionId
    $deadline = [DateTime]::UtcNow.AddSeconds(8)
    $observation = $null
    $lastError = $null
    $visibleWindowCount = 0
    $lastWindowDetails = $null
    $lastWindowHandle = [IntPtr]::Zero
    $selectedWindowSeen = $false
    $windowSummaries = [System.Collections.Generic.List[string]]::new()
    $script:lastObservationIssue = 'No visible, non-minimized top-level window belongs to the process.'
    while ([DateTime]::UtcNow -lt $deadline) {
        try { $null = Get-Process -Id $pidValue -ErrorAction Stop }
        catch { throw "Desktop process $pidValue exited before observation." }

        $matches = [System.Collections.Generic.List[object]]::new()
        try {
            $windows = [HelloWindowApi]::WindowsForProcess([uint32] $pidValue)
            $visibleWindowCount = $windows.Count
            foreach ($handle in $windows) {
                $identity = [HelloWindowApi]::Identity($handle)
                $title = [HelloWindowApi]::Title($handle)
                if ($windowSummaries.Count -lt 10) {
                    $windowSummaries.Add("window=$identity title='$title'")
                }
                if ($null -ne $selectedWindow -and $identity -eq $selectedWindow) {
                    $selectedWindowSeen = $true
                }
                if ($null -ne $selectedWindow -and $identity -ne $selectedWindow) { continue }
                $lastWindowHandle = $handle
                $lastWindowDetails = "window=$identity title='$title'"
                $candidate = Get-Observation $handle $mode $previous
                if ($null -eq $candidate) {
                    $lastWindowDetails += "; $script:lastObservationIssue"
                }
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
                    $image = Capture-Window $handle $destination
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
        $diagnostic = $lastWindowDetails
        if ($windowSummaries.Count -gt 0) {
            $diagnostic = "Enumerated windows: $($windowSummaries -join ', '). $diagnostic"
        }
        if ($diagnostic) {
            if ($lastWindowDetails) {
                $diagnostic += "; UI tree: $(Get-UiTreeSummary $lastWindowHandle)"
            }
        }
        if ($lastError) {
            if ($diagnostic) { $diagnostic += "; observer error: $lastError" }
            else { $diagnostic = "observer error: $lastError" }
        }
        if ($visibleWindowCount -eq 0) {
            throw "Process $pidValue stayed alive in Windows session $processSessionId but exposed no visible, non-minimized top-level window. $diagnostic"
        }
        if ($null -ne $selectedWindow) {
            if (-not $selectedWindowSeen) {
                throw "Selected window $selectedWindow was not among the $visibleWindowCount visible HWNDs for process $pidValue. $diagnostic"
            }
            throw "Window $selectedWindow in process $pidValue did not meet the observation condition. $diagnostic"
        }
        throw "Process $pidValue exposed $visibleWindowCount visible window(s), but none met the observation condition. $diagnostic"
    }

    [Console]::Out.WriteLine(($observation | ConvertTo-Json -Compress -Depth 4))
}
catch {
    Fail "Cannot observe the Hello window: $($_.Exception.Message)"
}
