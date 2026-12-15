Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)

Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName System.Drawing

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class DesktopWindowApi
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

    [StructLayout(LayoutKind.Sequential)]
    public struct Input
    {
        public uint Type;
        public InputUnion Data;
    }

    [StructLayout(LayoutKind.Explicit)]
    public struct InputUnion
    {
        [FieldOffset(0)] public MouseInput Mouse;
        [FieldOffset(0)] public KeyboardInput Keyboard;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct MouseInput
    {
        public int X;
        public int Y;
        public uint Data;
        public uint Flags;
        public uint Time;
        public IntPtr ExtraInfo;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct KeyboardInput
    {
        public ushort VirtualKey;
        public ushort ScanCode;
        public uint Flags;
        public uint Time;
        public IntPtr ExtraInfo;
    }

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr window);

    [DllImport("user32.dll")]
    public static extern bool ShowWindow(IntPtr window, int command);

    [DllImport("user32.dll")]
    private static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll")]
    private static extern bool AttachThreadInput(uint attach, uint attachTo, bool connect);

    [DllImport("user32.dll")]
    private static extern IntPtr SetFocus(IntPtr window);

    [DllImport("kernel32.dll")]
    private static extern uint GetCurrentThreadId();

    [DllImport("user32.dll")]
    private static extern bool SetCursorPos(int x, int y);

    [DllImport("user32.dll")]
    private static extern uint SendInput(uint count, Input[] inputs, int size);

    [DllImport("user32.dll")]
    private static extern IntPtr GetKeyboardLayout(uint thread);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
    private static extern short VkKeyScanExW(char character, IntPtr layout);

    private static readonly ushort[] ModifierKeys = { 0x10, 0x11, 0x12 };

    public static void Activate(IntPtr window)
    {
        ShowWindow(window, 9);
        var current = GetCurrentThreadId();
        uint processId;
        var foreground = GetForegroundWindow();
        var foregroundThread = GetWindowThreadProcessId(foreground, out processId);
        var targetThread = GetWindowThreadProcessId(window, out processId);
        AttachThreadInput(current, foregroundThread, true);
        AttachThreadInput(current, targetThread, true);
        SetForegroundWindow(window);
        SetFocus(window);
        AttachThreadInput(current, foregroundThread, false);
        AttachThreadInput(current, targetThread, false);
    }

    public static void Click(int x, int y)
    {
        SetCursorPos(x, y);
        var inputs = new Input[2];
        inputs[0].Type = 0;
        inputs[0].Data.Mouse.Flags = 0x0002;
        inputs[1].Type = 0;
        inputs[1].Data.Mouse.Flags = 0x0004;
        SendInput(2, inputs, Marshal.SizeOf<Input>());
    }

    public static void TypeText(IntPtr window, string text)
    {
        uint processId;
        var thread = GetWindowThreadProcessId(window, out processId);
        var layout = GetKeyboardLayout(thread);
        foreach (var character in text)
        {
            var key = VkKeyScanExW(character, layout);
            var modifiers = (key >> 8) & 0xff;
            if (key == -1 || (modifiers & ~0x07) != 0)
            {
                TypeUnicodeChar(character);
                continue;
            }
            SendVirtualKey((ushort) (key & 0xff), modifiers);
        }
    }

    private static void SendVirtualKey(ushort virtualKey, int modifiers)
    {
        var inputs = new List<Input>();
        for (var index = 0; index < ModifierKeys.Length; index++)
        {
            if ((modifiers & (1 << index)) != 0)
            {
                inputs.Add(KeyInput(ModifierKeys[index], false));
            }
        }
        inputs.Add(KeyInput(virtualKey, false));
        inputs.Add(KeyInput(virtualKey, true));
        for (var index = ModifierKeys.Length - 1; index >= 0; index--)
        {
            if ((modifiers & (1 << index)) != 0)
            {
                inputs.Add(KeyInput(ModifierKeys[index], true));
            }
        }
        var events = inputs.ToArray();
        var sent = SendInput((uint) events.Length, events, Marshal.SizeOf<Input>());
        if (sent != events.Length)
        {
            throw new InvalidOperationException(
                "SendInput failed with Win32 error " + Marshal.GetLastWin32Error());
        }
    }

    private static Input KeyInput(ushort virtualKey, bool up)
    {
        var input = new Input { Type = 1 };
        input.Data.Keyboard.VirtualKey = virtualKey;
        input.Data.Keyboard.Flags = up ? 0x0002u : 0u;
        return input;
    }

    private static void TypeUnicodeChar(char character)
    {
        var inputs = new Input[2];
        inputs[0].Type = 1;
        inputs[0].Data.Keyboard.ScanCode = character;
        inputs[0].Data.Keyboard.Flags = 0x0004;
        inputs[1].Type = 1;
        inputs[1].Data.Keyboard.ScanCode = character;
        inputs[1].Data.Keyboard.Flags = 0x0004 | 0x0002;
        var sent = SendInput(2, inputs, Marshal.SizeOf<Input>());
        if (sent != 2)
        {
            throw new InvalidOperationException(
                "SendInput failed with Win32 error " + Marshal.GetLastWin32Error());
        }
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

function Get-ElementText(
    [System.Windows.Automation.AutomationElement] $Element,
    [string] $Role
) {
    if ($null -eq $Element) { return $null }
    if ($Element.Current.IsOffscreen) { return $null }
    if ($Role -eq 'text_field') {
        $pattern = $null
        if ($Element.TryGetCurrentPattern(
            [System.Windows.Automation.ValuePattern]::Pattern,
            [ref] $pattern
        )) {
            return [string] $pattern.Current.Value
        }
        return ''
    }
    if ($Role -eq 'button') {
        $name = $Element.Current.Name
        if (-not [string]::IsNullOrEmpty($name)) { return $name }
        return ''
    }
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

function Get-ControlType($Selector) {
    switch ($Selector.role) {
        'text' { [System.Windows.Automation.ControlType]::Text }
        'image' { [System.Windows.Automation.ControlType]::Image }
        'text_field' { [System.Windows.Automation.ControlType]::Edit }
        'button' { [System.Windows.Automation.ControlType]::Button }
        'checkbox' { [System.Windows.Automation.ControlType]::CheckBox }
        'radio_button' { [System.Windows.Automation.ControlType]::RadioButton }
        default { throw "Unsupported accessibility role '$($Selector.role)'." }
    }
}

function Get-SelectedElement($Root, $Selector) {
    return Get-Element $Root $Selector.id (Get-ControlType $Selector)
}

function Get-NamedElement($Root, [string] $Name) {
    $condition = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::AutomationIdProperty,
        $Name
    )
    return $Root.FindFirst(
        [System.Windows.Automation.TreeScope]::Descendants,
        $condition
    )
}

function Invoke-Steps([IntPtr] $Handle, $Request) {
    if ($null -eq $Request.steps -or @($Request.steps).Count -eq 0) { return }
    [DesktopWindowApi]::Activate($Handle)
    Start-Sleep -Milliseconds 150
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($Handle)
    if ($null -eq $root) { throw 'UI Automation returned no root element for the window.' }
    foreach ($step in @($Request.steps)) {
        switch ($step.kind) {
            'press' {
                $element = Get-NamedElement $root $step.id
                if ($null -eq $element) {
                    throw "The input target '$($step.id)' is not present."
                }
                $rect = $element.Current.BoundingRectangle
                if ($rect.IsEmpty) { throw "The input target '$($step.id)' has no bounds." }
                [DesktopWindowApi]::Click(
                    [int] ($rect.X + $rect.Width / 2),
                    [int] ($rect.Y + $rect.Height / 2)
                )
                [DesktopWindowApi]::Activate($Handle)
                Start-Sleep -Milliseconds 100
                try { $element.SetFocus() } catch { }
                Start-Sleep -Milliseconds 100
            }
            'type_text' {
                if ($null -ne $step.text) {
                    [DesktopWindowApi]::TypeText($Handle, [string] $step.text)
                }
            }
            default { throw "Unsupported input step '$($step.kind)'." }
        }
        Start-Sleep -Milliseconds 120
    }
    Start-Sleep -Milliseconds 300
}

function Get-Observation([IntPtr] $Handle, $Request) {
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($Handle)
    if ($null -eq $root) {
        $script:lastObservationIssue = 'UI Automation returned no root element for the window.'
        return $null
    }
    foreach ($selector in $Request.absent) {
        if ($null -ne (Get-SelectedElement $root $selector)) {
            $script:lastObservationIssue = "Unexpected accessibility element '$($selector.id)'."
            return $null
        }
    }
    $frame = $root.Current.BoundingRectangle
    if ($frame.IsEmpty -or $frame.Width -le 0 -or $frame.Height -le 0) {
        $script:lastObservationIssue = 'The window has no visible bounds.'
        return $null
    }
    $targets = [System.Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
    foreach ($selector in $Request.required) {
        $targets.Add($selector.id, @{
            selector = $selector
            element = Get-SelectedElement $root $selector
            required = $true
        })
    }
    foreach ($group in $Request.collect) {
        $condition = [System.Windows.Automation.PropertyCondition]::new(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            (Get-ControlType $group)
        )
        $matchesByRole = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $condition)
        foreach ($candidate in $matchesByRole) {
            $current = $candidate.Current
            $id = $current.AutomationId
            if ([string]::IsNullOrEmpty($id) -or
                -not $id.StartsWith($group.id_prefix, [StringComparison]::Ordinal) -or
                $current.IsOffscreen -or $current.BoundingRectangle.IsEmpty -or
                -not $frame.IntersectsWith($current.BoundingRectangle) -or
                $current.BoundingRectangle.Width -le 0 -or $current.BoundingRectangle.Height -le 0) {
                continue
            }
            if ($targets.Contains($id)) {
                if ($null -eq $targets[$id].element -or
                    -not [System.Windows.Automation.Automation]::Compare($targets[$id].element, $candidate)) {
                    throw "Ambiguous accessibility identifier '$id'."
                }
                continue
            }
            $targets.Add($id, @{
                selector = @{ id = $id; role = $group.role; require_bounds = $true }
                element = $candidate
                required = $false
            })
        }
    }
    $elements = [System.Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
    foreach ($target in $targets.Values) {
        $selector = $target.selector
        $element = $target.element
        $text = Get-ElementText $element $selector.role
        if (-not $target.required -and $null -eq $text -and -not $element.Current.IsOffscreen) {
            $text = [string] $element.Current.Name
        }
        if ($null -eq $text) {
            $script:lastObservationIssue = "No visible text or name for '$($selector.id)'."
            return $null
        }
        if ($target.required -and [string]::IsNullOrEmpty($text) -and
            $selector.role -notin @('text_field', 'button')) {
            $script:lastObservationIssue = "No visible text or name for '$($selector.id)'."
            return $null
        }
        $rect = $element.Current.BoundingRectangle
        $bounds = $null
        if (-not $rect.IsEmpty) {
            $bounds = [pscustomobject] @{
                x = [double] $rect.X
                y = [double] $rect.Y
                width = [double] $rect.Width
                height = [double] $rect.Height
            }
        }
        if ($selector.require_bounds -and $null -eq $bounds) {
            $script:lastObservationIssue = "No bounding rectangle for '$($selector.id)'."
            return $null
        }
        $state = $null
        if ($selector.role -eq 'checkbox') {
            $pattern = $null
            if (-not $element.TryGetCurrentPattern(
                [System.Windows.Automation.TogglePattern]::Pattern,
                [ref] $pattern
            )) {
                $script:lastObservationIssue = "No TogglePattern for checkbox '$($selector.id)'."
                return $null
            }
            $state = switch ($pattern.Current.ToggleState) {
                ([System.Windows.Automation.ToggleState]::On) { 'checked' }
                ([System.Windows.Automation.ToggleState]::Indeterminate) { 'indeterminate' }
                default { 'unchecked' }
            }
        }
        if ($selector.role -eq 'radio_button') {
            $pattern = $null
            if (-not $element.TryGetCurrentPattern(
                [System.Windows.Automation.SelectionItemPattern]::Pattern,
                [ref] $pattern
            )) {
                $script:lastObservationIssue = "No SelectionItemPattern for radio button '$($selector.id)'."
                return $null
            }
            $state = if ($pattern.Current.IsSelected) { 'checked' } else { 'unchecked' }
        }
        $elements[$selector.id] = [pscustomobject] @{
            role = $selector.role
            enabled = $element.Current.IsEnabled
            text = $text
            bounds = $bounds
            border = $null
            state = $state
        }
    }
    if ($null -ne $Request.text_change) {
        $change = $Request.text_change
        if (-not $elements.Contains($change.id) -or $elements[$change.id].text -ceq $change.previous) {
            $script:lastObservationIssue = "The displayed text for '$($change.id)' has not changed."
            return $null
        }
    }
    return [pscustomobject] @{
        window = [UInt64] [DesktopWindowApi]::Identity($Handle)
        window_bounds = [pscustomobject] @{
            x = $frame.X
            y = $frame.Y
            width = $frame.Width
            height = $frame.Height
        }
        elements = $elements
    }
}

function Test-Color([System.Drawing.Color] $Actual, [int[]] $Expected, [int] $Tolerance) {
    return [Math]::Abs([int] $Actual.R - $Expected[0]) -le $Tolerance -and
        [Math]::Abs([int] $Actual.G - $Expected[1]) -le $Tolerance -and
        [Math]::Abs([int] $Actual.B - $Expected[2]) -le $Tolerance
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
    $rectangle = [DesktopWindowApi+Rectangle]::new()
    if (-not [DesktopWindowApi]::GetWindowRect($Handle, [ref] $rectangle)) {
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
            $printed = [DesktopWindowApi]::PrintWindow($Handle, $deviceContext, 2)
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
    [DesktopWindowApi+Rectangle] $Rectangle,
    [int] $Width,
    [int] $Height
) {
    foreach ($column in 1..5) {
        $x = $Rectangle.Left + [int] (($Width - 1) * $column / 6)
        foreach ($row in 1..5) {
            $y = $Rectangle.Top + [int] (($Height - 1) * $row / 6)
            if (-not [DesktopWindowApi]::OwnsScreenPoint($Handle, $x, $y)) {
                return $false
            }
        }
    }
    return $true
}

function Test-Pixels([System.Drawing.Bitmap] $Image, $Samples) {
    foreach ($sample in $Samples) {
        $x = [int] [Math]::Floor($Image.Width * $sample.x_percent / 100)
        $y = [int] [Math]::Floor($Image.Height * $sample.y_percent / 100)
        $actual = $Image.GetPixel($x, $y)
        $matched = $false
        foreach ($color in $sample.colors) {
            if (Test-Color $actual $color $sample.tolerance) {
                $matched = $true
                break
            }
        }
        if (-not $matched) { return $false }
    }
    return $true
}

try {
    [DesktopWindowApi]::EnablePerMonitorDpi()
    $scriptArguments = @($args)
    if ($scriptArguments.Count -ne 2) {
        throw 'Expected a desktop process identifier and a request file.'
    }
    $pidValue = 0
    if (-not [int]::TryParse($scriptArguments[0], [ref] $pidValue) -or $pidValue -le 0) {
        throw 'Expected a positive desktop process identifier.'
    }
    $request = Get-Content -LiteralPath $scriptArguments[1] -Encoding UTF8 -Raw | ConvertFrom-Json
    $selectedWindow = $request.window
    $destination = $request.capture

    $desktopProcess = Get-Process -Id $pidValue -ErrorAction Stop
    $processSessionId = $desktopProcess.SessionId
    $clock = [System.Diagnostics.Stopwatch]::StartNew()
    $observation = $null
    $lastError = $null
    $visibleWindowCount = 0
    $lastWindowDetails = $null
    $lastWindowHandle = [IntPtr]::Zero
    $selectedWindowSeen = $false
    $windowSummaries = [System.Collections.Generic.List[string]]::new()
    $script:lastObservationIssue = 'No visible, non-minimized top-level window belongs to the process.'
    if ($null -ne $request.steps -and @($request.steps).Count -gt 0) {
        $stepDeadline = [DateTime]::UtcNow.AddMilliseconds($request.timeout_millis)
        while ($true) {
            $stepWindows = @([DesktopWindowApi]::WindowsForProcess([uint32] $pidValue) |
                Where-Object {
                    $null -eq $selectedWindow -or
                    [DesktopWindowApi]::Identity($_) -eq $selectedWindow
                })
            if ($stepWindows.Count -eq 1) {
                Invoke-Steps $stepWindows[0] $request
                break
            }
            if ([DateTime]::UtcNow -ge $stepDeadline) {
                Fail 'The desktop process exposed no single window for its input steps.'
            }
            Start-Sleep -Milliseconds 50
        }
    }
    while ($clock.ElapsedMilliseconds -lt $request.timeout_millis) {
        try { $null = Get-Process -Id $pidValue -ErrorAction Stop }
        catch { throw "Desktop process $pidValue exited before observation." }

        $matches = [System.Collections.Generic.List[object]]::new()
        try {
            $windows = [DesktopWindowApi]::WindowsForProcess([uint32] $pidValue)
            $visibleWindowCount = $windows.Count
            foreach ($handle in $windows) {
                $identity = [DesktopWindowApi]::Identity($handle)
                $title = [DesktopWindowApi]::Title($handle)
                if ($windowSummaries.Count -lt 10) {
                    $windowSummaries.Add("window=$identity title='$title'")
                }
                if ($null -ne $selectedWindow -and $identity -eq $selectedWindow) {
                    $selectedWindowSeen = $true
                }
                if ($null -ne $selectedWindow -and $identity -ne $selectedWindow) { continue }
                $lastWindowHandle = $handle
                $lastWindowDetails = "window=$identity title='$title'"
                $candidate = Get-Observation $handle $request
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
            $borderSelectors = @($request.required | Where-Object {
                $property = $_.PSObject.Properties['border']
                $null -ne $property -and $null -ne $property.Value
            })
            if (@($request.pixels).Count -gt 0 -or $destination -or $borderSelectors.Count -gt 0) {
                $image = $null
                try {
                    $image = Capture-Window $handle $destination
                    if (-not (Test-RenderedImage $image)) {
                        $lastError = 'The selected window capture is blank.'
                    }
                    elseif (-not (Test-Pixels $image $request.pixels)) {
                        $lastError = 'The selected window does not match the requested pixels.'
                    }
                    else {
                        $bordersMatch = $true
                        if ($borderSelectors.Count -gt 0) {
                            $windowRect = [DesktopWindowApi+Rectangle]::new()
                            if (-not [DesktopWindowApi]::GetWindowRect($handle, [ref] $windowRect)) {
                                $bordersMatch = $false
                                $lastError = 'Cannot read the selected window bounds.'
                            }
                        }
                        foreach ($selector in $borderSelectors) {
                            if (-not $bordersMatch) { break }
                            $element = $candidate.elements[$selector.id]
                            if ($null -eq $element -or $null -eq $element.bounds) {
                                $bordersMatch = $false
                                $lastError = "No bounds for border element '$($selector.id)'."
                                break
                            }
                            $matched = $false
                            $seen = $null
                            $samples = [System.Collections.Generic.List[string]]::new()
                            foreach ($offset in -2, -1, 0, 1, 2, 3) {
                                $x = [int] ($element.bounds.x - $windowRect.Left + $offset)
                                $y = [int] ($element.bounds.y - $windowRect.Top + $element.bounds.height / 2)
                                if ($x -lt 0 -or $y -lt 0 -or
                                    $x -ge $image.Width -or $y -ge $image.Height) {
                                    continue
                                }
                                $pixel = $image.GetPixel($x, $y)
                                $seen = $pixel
                                $samples.Add(
                                    "$x,$y=#$($pixel.R.ToString('X2'))$($pixel.G.ToString('X2'))$($pixel.B.ToString('X2'))"
                                )
                                foreach ($color in @($selector.border.colors)) {
                                    if (Test-Color $pixel $color $selector.border.tolerance) {
                                        $matched = $true
                                        break
                                    }
                                }
                                if ($matched) {
                                    $element.border = @($pixel.R, $pixel.G, $pixel.B)
                                    break
                                }
                            }
                            if (-not $matched) {
                                $bordersMatch = $false
                                if ($null -eq $seen) {
                                    $lastError = "The element '$($selector.id)' lies outside the capture."
                                }
                                else {
                                    $lastError = "The element '$($selector.id)' does not show the requested border: R=$($seen.R) G=$($seen.G) B=$($seen.B); text='$($element.text)'; samples=$($samples -join '; ')."
                                }
                                if ($destination -and $null -ne $image) {
                                    $image.Save(
                                        "$destination.diagnostic-border.png",
                                        [System.Drawing.Imaging.ImageFormat]::Png
                                    )
                                }
                                break
                            }
                        }
                        if ($bordersMatch) {
                            if ($destination) {
                                $image.Save($destination, [System.Drawing.Imaging.ImageFormat]::Png)
                            }
                            $observation = $candidate
                        }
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
    Fail "Cannot observe the desktop window: $($_.Exception.Message)"
}
