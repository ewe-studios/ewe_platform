# Run only on a disposable native Windows test host with local account rights.
param([ValidatePattern('^[a-zA-Z0-9_-]+$')][string]$ProductPipe, [switch]$Squat)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Runtime.Versioning;
using System.Security.Principal;
using Microsoft.Win32.SafeHandles;

[SupportedOSPlatform("windows")]
public static class PrivatePipeProbe {
    private const uint PipeAccessDuplex = 3;
    private const uint FirstPipeInstance = 0x00080000;
    private const uint RejectRemoteClients = 8;
    private const uint ClientAccess = 0x00100083;
    private const uint OpenExisting = 3;
    private const uint IdentificationSecurityQos = 0x00110000;
    private const int AccessDenied = 5;
    private const int PipeConnected = 535;
    private const int NetworkLogon = 3;

    [StructLayout(LayoutKind.Sequential)]
    private struct SecurityAttributes {
        public uint Length;
        public IntPtr SecurityDescriptor;
        public int Inherit;
    }

    [DllImport("advapi32.dll", EntryPoint = "ConvertStringSecurityDescriptorToSecurityDescriptorW",
        CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool ConvertDescriptor(string sddl, uint revision, out IntPtr result,
        IntPtr size);

    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool LogonUser(string username, string domain, string password,
        int logonType, int provider, out SafeAccessTokenHandle token);

    [DllImport("kernel32.dll")]
    private static extern IntPtr LocalFree(IntPtr memory);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern SafeFileHandle CreateNamedPipe(string name, uint openMode,
        uint pipeMode, uint instances, uint outputBuffer, uint inputBuffer, uint timeout,
        ref SecurityAttributes attributes);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern SafeFileHandle CreateFile(string name, uint access, uint share,
        IntPtr attributes, uint disposition, uint flags, IntPtr template);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool ConnectNamedPipe(SafeFileHandle pipe, IntPtr overlapped);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool GetNamedPipeServerProcessId(SafeFileHandle pipe, out uint id);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool WriteFile(SafeFileHandle pipe, byte[] data, uint length,
        out uint count, IntPtr overlapped);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool ReadFile(SafeFileHandle pipe, byte[] data, uint length,
        out uint count, IntPtr overlapped);

    private static SafeFileHandle Bind(string name, ref SecurityAttributes attributes) {
        return CreateNamedPipe(name, PipeAccessDuplex | FirstPipeInstance, RejectRemoteClients,
            2, 4096, 4096, 1000, ref attributes);
    }

    private static SafeFileHandle Open(string name) {
        return CreateFile(name, ClientAccess, 0, IntPtr.Zero,
            OpenExisting, IdentificationSecurityQos, IntPtr.Zero);
    }

    private static void Require(bool condition, string failure) {
        if (!condition) throw new InvalidOperationException(failure);
    }

    private static void ExchangeByte(SafeFileHandle sender, SafeFileHandle receiver, byte value) {
        byte[] sent = { value };
        if (!WriteFile(sender, sent, 1, out uint wrote, IntPtr.Zero))
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Write proof byte");
        Require(wrote == 1, "Expected one written proof byte");
        byte[] received = { 0 };
        if (!ReadFile(receiver, received, 1, out uint read, IntPtr.Zero))
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Read proof byte");
        Require(read == 1 && received[0] == value, "Expected the same proof byte");
    }

    public static void CheckOtherAccount(string name, string otherUser, string otherPassword, string otherSid) {
    if (!LogonUser(otherUser, Environment.MachineName, otherPassword,
            NetworkLogon, 0, out SafeAccessTokenHandle other))
        throw new Win32Exception(Marshal.GetLastWin32Error(), "Acquire the second local account token");
    using (other) {
        int denied = WindowsIdentity.RunImpersonated(other, () => {
            using WindowsIdentity actual = WindowsIdentity.GetCurrent();
            Require(actual.User?.Value == otherSid, "Expected the second local account token");
            using SafeFileHandle foreign = Open(name);
            return foreign.IsInvalid ? Marshal.GetLastWin32Error() : 0;
        });
        Require(denied == AccessDenied, "Expected the second local account to receive access denied");
    }
    }

    public static void HoldForeignPipe(string name, string otherUser, string otherPassword, string otherSid) {
        using WindowsIdentity owner = WindowsIdentity.GetCurrent();
        string ownerSid = owner.User?.Value ?? throw new InvalidOperationException("Missing owner SID");
        if (!LogonUser(otherUser, Environment.MachineName, otherPassword,
                NetworkLogon, 0, out SafeAccessTokenHandle other))
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Acquire the foreign server token");
        using (other) {
            WindowsIdentity.RunImpersonated(other, () => {
                // Make the pipe accessible to the client so its independent owner check must run.
                string sddl = "O:" + otherSid + "D:P(A;;GA;;;" + otherSid + ")(A;;GA;;;" + ownerSid + ")";
                if (!ConvertDescriptor(sddl, 1, out IntPtr descriptor, IntPtr.Zero))
                    throw new Win32Exception(Marshal.GetLastWin32Error(), "Create foreign pipe ACL");
                try {
                    var attributes = new SecurityAttributes {
                        Length = (uint)Marshal.SizeOf<SecurityAttributes>(),
                        SecurityDescriptor = descriptor
                    };
                    using SafeFileHandle server = Bind(name, ref attributes);
                    if (server.IsInvalid)
                        throw new Win32Exception(Marshal.GetLastWin32Error(), "Bind the foreign pipe");
                    Console.WriteLine("FOREIGN_PIPE_READY");
                    Require(Console.ReadLine() == "checked", "Expected the client to check the owner");
                } finally {
                    LocalFree(descriptor);
                }
            });
        }
    }

    public static void Run(string name, string otherUser, string otherPassword, string otherSid) {
        using WindowsIdentity owner = WindowsIdentity.GetCurrent();
        string ownerSid = owner.User?.Value ?? throw new InvalidOperationException("Missing owner SID");
        Require(ownerSid != otherSid, "The two local accounts must use different identifiers");
        if (!ConvertDescriptor("D:P(A;;GA;;;" + ownerSid + ")", 1, out IntPtr descriptor, IntPtr.Zero))
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Create protected pipe ACL");
        try {
            var attributes = new SecurityAttributes {
                Length = (uint)Marshal.SizeOf<SecurityAttributes>(),
                SecurityDescriptor = descriptor,
                Inherit = 0
            };
            using SafeFileHandle server = Bind(name, ref attributes);
            if (server.IsInvalid)
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Bind the protected pipe");
            using SafeFileHandle duplicate = Bind(name, ref attributes);
            int collision = Marshal.GetLastWin32Error();
            Require(duplicate.IsInvalid && collision == AccessDenied,
                "Expected a competing first bind to fail with access denied");

            CheckOtherAccount(name, otherUser, otherPassword, otherSid);

            using SafeFileHandle client = Open(name);
            if (client.IsInvalid)
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Connect as the pipe owner");
            if (!GetNamedPipeServerProcessId(client, out uint serverId))
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Read the pipe server process identity");
            Require(serverId == (uint)Environment.ProcessId, "Expected the fixture's server process");
            if (!ConnectNamedPipe(server, IntPtr.Zero) && Marshal.GetLastWin32Error() != PipeConnected)
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Accept the owner's connection");
            ExchangeByte(client, server, 17);
            ExchangeByte(server, client, 29);
        } finally {
            LocalFree(descriptor);
        }
    }
}
'@

$nonce = [Guid]::NewGuid().ToString('N')
$account = 'ewep' + $nonce.Substring(0, 12)
$plain = [Guid]::NewGuid().ToString('N') + 'Aa1!'
$secret = ConvertTo-SecureString -String $plain -AsPlainText -Force
$created = $false
try {
    $user = New-LocalUser -Name $account -Password $secret
    $created = $true
    Add-LocalGroupMember -SID 'S-1-5-32-545' -Member $user
    if ($ProductPipe) {
        $productName = "\\.\pipe\$ProductPipe"
        if ($Squat) {
            [PrivatePipeProbe]::HoldForeignPipe($productName, $account, $plain, $user.SID.Value)
        } else {
            [PrivatePipeProbe]::CheckOtherAccount($productName, $account, $plain, $user.SID.Value)
        }
    } else {
        [PrivatePipeProbe]::Run("\\.\pipe\ewe-sandbox-proof-$nonce", $account, $plain, $user.SID.Value)
    }
} finally {
    if ($created) {
        Remove-LocalUser -Name $account
        if (Get-LocalUser -Name $account -ErrorAction SilentlyContinue) {
            throw 'The temporary account still exists'
        }
    }
    $secret.Dispose()
}
Write-Output ('Windows named pipe proof passed on ' + [Environment]::OSVersion.Version)
if ($Squat) {
    Write-Output 'Foreign pipe owner fixture released. Temporary account cleanup passed.'
} elseif ($ProductPipe) {
    Write-Output 'The product pipe denied a second account. Temporary account cleanup passed.'
} else {
    Write-Output 'Owner duplex I/O, second account denial, first-instance collision, and account cleanup passed.'
}
