# local_deployer

Worktree: .worktrees/sandbox-agent-closure

Workbench: sandbox-agent-closure

## Assignment

Integrate local Worker publication with named native deployment for #2666. Own the native client and its tests on the Mac.

## 1 · verifying

Integrate named Worker publication, selection and cleanup with local credentials. Add tests for endpoint, caller and cleanup batch checks. Restore the six dependency files under issue #2695. The locked native test builds dependencies on the Mac.

## 2 · active

Seven named client tests pass on macOS after the syn 2 repair for #2695. Verification continues.

## 3 · verifying

Add durable pending receipt discovery and explicit abandon. Restore the native deployment fixture with two owners and a late cancellation. Fix the fixture path after the first run. The locked test and lint wait for the shared target.

## 4 · active

Eight native tests pass with locked dependencies. They cover two owners, separate modules, interruption, cancellation and cleanup. The broader run stalls in the external root file system check.

## 5 · verifying

Eight focused native tests pass on macOS. The wider run passes 200 tests and finds one outdated procedure count. The server worker corrects that count. Fix three test style findings. The wider rerun and lint wait for the shared build lock.

## 6 · completed

Finish named Worker publication and cleanup on the native client. Protect the saved receipt during cleanup. Read the driver before stop and preserve the Python stop path. Confirm interrupted cleanup recovery and update the guide.

Evidence: The macOS integration run passes 202 tests with four artifact-network tests filtered. Clippy passes with warnings denied. The stop and cleanup command help matches the guide.
