# ios_live_sim_runner

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Build and launch an iOS validation app on the booted iPhone 18 Pro Simulator and verify live lossless PNG capture and MobileControlTree/InProcessWindowObserver.

## 1 · completed

Built, installed, and launched live UIKit app io.ewe.inspect.LiveApp (PID 89215) on booted iPhone 18 Pro Simulator (iOS 27.0) using worktree MobileControlTree.swift and InProcessWindowObserver.swift. Verified live captureSynchronizedFrame JSON (36 nodes, 4 focus-order nodes, secret redacted) and lossless PNG (1206x2622 @3x).

Evidence: io.ewe.inspect.LiveApp running on 3EB9B00E-CB1F-43CE-9112-87F089994590; /tmp/ios-app-live.png (1206x2622, 186583B); /tmp/ios-inprocess-frame.json (36 nodes, secret not present); /tmp/ios-inprocess-frame.png (1206x2622, 175594B)
