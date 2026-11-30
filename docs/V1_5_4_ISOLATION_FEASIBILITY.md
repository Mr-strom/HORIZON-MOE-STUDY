# V1.5.4 — existing VM feasibility

2 November 2026, Asia/Calcutta. **No suitable ready isolated VM was located. Preserved C/D code remains unexecuted.** This does not block the independent synthetic Rust cache research.

## Scoped read-only assessment

Checked PATH for VBoxManage, VirtualBox, vmrun, vmplayer, prlctl and qemu-system-x86_64: none returned. Checked the conventional Program Files Oracle VirtualBox, VMware Workstation/Player and QEMU executable locations: absent. Checked Oracle VirtualBox HKLM/HKCU/WOW6432Node registration and VMware Workstation/Player registration: absent. `%USERPROFILE%\.VirtualBox\VirtualBox.xml` also absent. No recursive scan of private directories, virtual disks or unrelated projects was made. Custom/portable installations elsewhere are therefore unknown, not proven nonexistent.

V1.5.3's retained evidence: Windows Sandbox absent on CoreSingleLanguage/Home; Docker engine pipe absent, WSL lists Docker's managed distribution. These are prior observations, not newly retested engine checks. WSL alone or a host Job Object does not establish the required boundary. No hypervisor, engine or guest was started in this milestone. No feature, firmware, driver, package or virtualization setting changed; no installer/OS image downloaded; no administrator operation attempted.

| Required inspection | Current evidence |
|---|---|
| Hypervisor and guest OS | No candidate executable/registered VirtualBox guest registry found in scoped checks; guest unknown |
| Network adapters | Unverified; no guest to inspect; do not assume offline |
| Shared folders / host drives | Unverified; no candidate configuration inspected |
| Clipboard / drag-and-drop | Unverified |
| Host devices / USB / GPU | Unverified |
| Guest CPU/RAM | Unverified |
| Disposable snapshot/teardown | Unverified |
| Read-only code/test transfer | Not established |
| Ready for generated Python | **No** |

Exact read-only commands used Get-Command, Test-Path on the listed conventional paths/keys, and no VM launch commands. A blank Get-Command result is absence from PATH, not a failed claim about every installed product. See TEST_RESULTS.md for commands and preservation evidence.

## Recommended setup for a future explicit approval

Prefer a maintained VirtualBox base installation with a small disposable Linux guest and offline Python, or an already provisioned equivalent VM the user identifies. This is a proposal, not authorization or a verified installation. Installing a host hypervisor introduces drivers and can require privileged installation: **do not do it under this task**. Present exact official installer/image versions, sizes, licenses, SHA-256 values and destinations before requesting approval for any download/install; guest disk creation also needs an explicit disk-space budget. No Extension Pack or Guest Additions are needed for this initial experiment.

Proposed configuration for review: one virtual CPU,2GiB guest RAM, small bounded disposable virtual disk; all guest NICs disabled (no NAT, bridge, host-only or internal connection); no shared folders, clipboard, drag-and-drop, USB pass-through, host physical disk, audio, webcam, remote display or3D acceleration. No host credentials or user profile in the guest. Transfer only a manifest, exact C/D working source,12-case suite and trusted evaluator via a read-only ISO attachment. The guest runtime must already be approved/verified; do not fetch packages at execution time. ISO input avoids exposing the whole checkout through a writable or read-only shared folder.

Oracle documents virtual optical media, VM resource/settings and snapshots in [Working with VMs](https://docs.oracle.com/en/virtualization/virtualbox/7.2/user/working-with-vms.html); shared folders, clipboard and drag-and-drop are additional integrations described under [Guest Additions](https://docs.oracle.com/en/virtualization/virtualbox/7.2/user/guestadditions.html). Their availability is not proof that a particular guest is configured securely. Validate every setting before a run.

Prepare a clean powered-off snapshot/disposable clone before candidates. Run as an unprivileged guest user, one candidate per fresh clone. Proposed child limits:256MiB address space,1CPU-second,5seconds wall time, no child processes,16KiB bounded combined output. Enforce these inside the isolated guest and use an outer VM watchdog/teardown policy. A snapshot alone does not stop host access or exfiltration; disconnected devices/network and absent secrets remain necessary. Initially display a bounded result JSON inside the guest and transcribe/review it, without enabling a writable host result share. Verify guest destruction/clone discard and detached input media afterward. All enforcement/result/cleanup behavior remains unimplemented and unverified.

Approval gates remain separate: (1) any installation/image/disk provisioning, (2) assessed configuration/teardown plan, (3) the specific C/D12-case execution. Do not ask for execution consent as a substitute for missing isolation. The next isolation action is to identify an existing custom-location VM or obtain approval for a concrete provisioning proposal; no generated-code execution is currently feasible under the verified conditions.

Original C/D transcripts, exact working-source hashes and12-case manifest remain in artifacts/v1_5_3-static. Current preserved sources have not been changed or loaded as Python modules. AST eligibility remains a static review, not proof of arbitrary Python safety.
