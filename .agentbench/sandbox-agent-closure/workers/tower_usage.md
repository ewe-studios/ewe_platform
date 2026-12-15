# tower_usage

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Measure the full Dark Tower home filesystem and identify the largest space consumers

## 1 · active

Dark Tower df shows 1522116329472 bytes used once across / and /home. Btrfs data uses 1492790050816 bytes. Duplicated metadata uses 28788948992 bytes. Duplicated system uses 458752 bytes. Global reserve accounts for 536870912 bytes. The six subvolumes include package cache, logs, machines and portables. No snapshot entries. Measuring directory totals.

## 2 · active

Allocated bytes from du before compression and extent sharing: / 365276319744 includes /var/lib/containerd 281221640192 and Docker 5127032832. Separate /var/cache/pacman/pkg 95374139392, /var/log 2485047296, machines and portables zero. No snapshots or open deleted regular files observed. Quotas disabled. Home scan continues.

## 3 · active

du -x completed with zero errors. /home totals 2236235481088 allocated bytes before compression and sharing. ~/.local/share 1853213155328 dominates. ~/.cache 122448261120 includes foundation_testbed 78764457984. Ollama 82317115392, cargo-targets 62476619776, Dev 31620227072. Three sparse .img files each show 128 GiB apparent, allocated 114057248768, 66439647232, 53437800448 bytes. Checking physical extents now.

## 4 · active

Btrfs physical extent scan counts shared extents once at first reference. Home 1187.22 GB. Builds 886.45 GB physical, 2179.01 GB apparent. native-lan-dc7e26a3c 452.18 GB, local-ci-ai.1HuxkUmr 115.80 GB, two Windows trials 269.46 GB combined. No active process references builds. Running operator uses sibling bin. Trash empty. Retain Windows disks per ci/platform-images/tower-windows-native.md pending mount checks. Checking generated Cargo outputs.

## 5 · active

External removal confirmed. An rm process holds native-lan-dc7e26a3c. Cargo also runs. local-ci-ai target no longer has any debug, release or uat deps. Holding all removals. Latest df 1256670691328 used and 731074002944 available, 64%. No action by this worker.

## 6 · completed

Read-only diagnostics complete. Initial df used 1522116329472 bytes. Latest df used 1067228766208 bytes, available 917320359936 bytes, 54 percent. External rm and Cargo remain active. No removal by this worker. Earlier root data measured 208326365184 physical bytes, home 1187221671936, package cache 95352381440 and logs 1679294464. These live scans count each physical extent once and differ in time. The local-ci-ai target stayed at 246140301312 du bytes. Missing deps alone does not establish deletion. Debug and uat incremental directories show 14654328832 and 68702146560 exclusive logical bytes. Last changes were December 11. Neither has a confirmed physical reclaim estimate. Preserve all while external cleanup runs. Both Windows disks remain bound to stopped containers.

Evidence: Dark Tower df -B1, btrfs filesystem usage and du, subvolume list, read-only extent tree search, du -x, process and mount checks, Docker bindings. No snapshot or deleted open file observed.
