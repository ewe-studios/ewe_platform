import Foundation
import Virtualization

final class Delegate: NSObject, VZVirtualMachineDelegate {
    func guestDidStop(_ virtualMachine: VZVirtualMachine) {
        FileHandle.standardError.write(Data("Guest powered off.\n".utf8))
        exit(EXIT_SUCCESS)
    }

    func virtualMachine(_ virtualMachine: VZVirtualMachine, didStopWithError error: Error) {
        FileHandle.standardError.write(Data("Guest stopped: \(error)\n".utf8))
        exit(EXIT_FAILURE)
    }
}

guard CommandLine.arguments.count == 5 else {
    fatalError("Usage: nested-linux DISK LINUX_KERNEL INITRD SHARE")
}
guard VZGenericPlatformConfiguration.isNestedVirtualizationSupported else {
    fatalError("This host does not support nested virtualization")
}
let args = CommandLine.arguments
let configuration = VZVirtualMachineConfiguration()
let platform = VZGenericPlatformConfiguration()
platform.isNestedVirtualizationEnabled = true
configuration.platform = platform
configuration.cpuCount = 6
configuration.memorySize = 6 * 1024 * 1024 * 1024

let boot = VZLinuxBootLoader(kernelURL: URL(fileURLWithPath: args[2]))
boot.initialRamdiskURL = URL(fileURLWithPath: args[3])
boot.commandLine = "console=hvc0 root=/dev/vda1 rw rootwait init=/bin/bash"
configuration.bootLoader = boot

let disk = try VZDiskImageStorageDeviceAttachment(url: URL(fileURLWithPath: args[1]), readOnly: false)
configuration.storageDevices = [VZVirtioBlockDeviceConfiguration(attachment: disk)]
configuration.entropyDevices = [VZVirtioEntropyDeviceConfiguration()]

let network = VZVirtioNetworkDeviceConfiguration()
network.attachment = VZNATNetworkDeviceAttachment()
configuration.networkDevices = [network]

let serial = VZVirtioConsoleDeviceSerialPortConfiguration()
serial.attachment = VZFileHandleSerialPortAttachment(
    fileHandleForReading: .standardInput, fileHandleForWriting: .standardOutput
)
configuration.serialPorts = [serial]

let sharedDirectory = VZSharedDirectory(url: URL(fileURLWithPath: args[4]), readOnly: false)
let filesystem = VZVirtioFileSystemDeviceConfiguration(tag: "eweproof")
filesystem.share = VZSingleDirectoryShare(directory: sharedDirectory)
configuration.directorySharingDevices = [filesystem]

try configuration.validate()
FileHandle.standardError.write(Data("Nested virtualization enabled. Configuration validated.\n".utf8))
let virtualMachine = VZVirtualMachine(configuration: configuration)
let delegate = Delegate()
virtualMachine.delegate = delegate
virtualMachine.start { result in
    if case .success = result {
        FileHandle.standardError.write(Data("Guest started.\n".utf8))
    }
    if case .failure(let error) = result {
        FileHandle.standardError.write(Data("Unable to start guest: \(error)\n".utf8))
        exit(EXIT_FAILURE)
    }
}
RunLoop.main.run()
