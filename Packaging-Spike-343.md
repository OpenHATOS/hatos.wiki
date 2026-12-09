# Compare APK with a minimal HATOS package manifest

[All packaging spike reports](https://github.com/OpenHATOS/hatos/wiki/Packaging-Spike-Reports) · [Issue #343](https://github.com/OpenHATOS/hatos/issues/343)

Both backends staged the shared fixtures. APK caught a path conflict at apply, while the manifest caught it during planning.

The report records the commands and evidence from the local spike checkout. Paths to fixture sources, logs and images are references to those local artifacts.

The host experiment compares genuine APK v3 artifacts with gzip tar archives and a small JSON manifest. Both install the same AArch64-targeted payloads into disposable staging trees. APK provides signed packages and indexes, version selection, an explicit world file, installed state and dependency cleanup. Its dry run accepted a conflicting owned path that its apply step rejected. HATOS would need a file ownership check before presenting an APK plan as ready to apply, or it could report the conflict after a disposable staging attempt. The manifest detected the collision during planning.

Sources and scope · [#343](https://github.com/OpenHATOS/hatos/issues/343), [#339](https://github.com/OpenHATOS/hatos/issues/339), [Package Management Research](https://github.com/OpenHATOS/hatos/wiki/Package-Management-Research).

**Status** · Both the scratch comparison and the follow-up with the four real #339 binaries completed five repetitions.

## Method

- Used an unprivileged x86-64 Fedora 45 host and APK 3.0.11-r0. APK used its own resolver, archive reader and database with an explicit AArch64 architecture and local index, with `--no-network --no-scripts` for staging, including simulation. Package construction passed no lifecycle scripts or triggers. The retained APK metadata dumps show the paths and dependencies. The test signed all six packages and both indexes with a throwaway RSA key, then loaded them with only its public key directory. The fixture key carries no release authority.
- The indexes model two repository snapshots. The initial one exposes v1 of the CLI and GUI and the latest adds v2. Both versions of both apps depend on the exact same asset package. A separate package claims the CLI's executable path. A request for CLI v9 exercises a missing exact version. No packages are fetched during staging. Explicit requests and retired payload paths are part of the test.
- Each run starts at an empty generation. The harness copies the current tree for each step, plans and applies against that disposable copy, and switches a host-side symlink only after success. It checks path lists, file modes, lengths and SHA-256 against the fixtures. It switches back to the retained v1 tree after both apps have been removed and verifies its contents. The symlink switch tests host namespace behavior. Durability, process lifetime and launcher behavior need guest and hardware verification.
- The manifest implementation handles this fixture catalog's numeric versions, mandatory dependencies, file ownership, exact pins and archive digests. It uses a deterministic order and a private candidate tree. Its trusted local JSON index is unsigned. The comparison includes APK's signing overhead and does not give the prototype equivalent repository authentication.
- Scratch inputs use deterministic 128 KiB CLI and 4 MiB GUI placeholders, a 64 KiB shared asset, a representative launcher record and a versioned file that disappears on upgrade. The real-fixture run substitutes the four #339 binaries in those same payload layouts and retains the shared asset, launcher record and conflict probe.

## Results by operation

| Operation | APK | Minimal manifest |
| --- | --- | --- |
| Install first app | Reports the CLI and common package as installs | JSON reports both additions, explicit request, dependency reason and archive bytes |
| Install second app | Installs GUI and reuses common | Adds GUI and lists both apps as reasons to retain common |
| Upgrade both | Reports CLI and GUI version transitions | JSON reports old and new versions and retains common |
| Remove CLI | Purges CLI and retains GUI and common | Matches APK payload |
| Remove last app | Purges GUI and the now-orphaned common asset | Matches APK payload and leaves no package-owned files |
| Conflict | Simulation exits 0 and lists the install. Apply rejects the overwrite and puts the failed package in the candidate's world/database | Plan and apply reject the named path and both owners before writing payload or state |
| Unavailable v9 | Solver reports the available candidate and the unsatisfied world pin | JSON planner reports the unavailable exact request |
| Restore retained v1 | Common host harness restores both original apps and their common asset | Same harness and verified payload |

The harness repeated every plan on the first repetition of each backend and compared the outputs byte-for-byte. The manifest gives structured changes, dependency reasons and compressed archive byte estimates. APK's native transaction output gives install, upgrade and purge lines and a final installed-size summary. The v3 indexes and APK world/installed database provide data for a HATOS adapter to add artifact identity, reasons and a stable output contract. The failed APK candidate contained the conflicting package in both the world file and installed database, with its payload incomplete and the preexisting CLI file intact. The harness retained that candidate for inspection. Promotion must depend on apply success and candidate validation.

## Build, publish and activate

APK replaces the design and maintenance of an archive writer, index format, signing/enforcement for local packages, a version/dependency resolver, installed package records and ordinary orphan cleanup. The spike emits six packages and two signed indexes with native commands and a one-time throwaway key setup. The manifest emits six normalized tar.gz files and two local indexes with Python's standard library. It needs HATOS-owned version and dependency semantics, inventory checks, a plan schema and an authenticated publication layer if shipped. Its simple greedy version choice lacks general constraint solving and backtracking. Its catalog records AArch64, and the prototype assumes that one target when selecting artifacts. Each APK index command reads and verifies the package artifacts it indexes. The timings below include artifact and index generation and exclude compilation of the common app binaries, tool bootstrap and key generation. Key setup is measured separately in the CSV. Native compression defaults differ. APK preserves the input tree’s host ownership names and timestamps in the package metadata. The manifest normalizes tar ownership and timestamps. The reported commands reproduce the comparison and its inputs, while APK keys are regenerated for each cohort.

Either backend leaves HATOS responsible for compatible signed catalog selection and freshness, the download cache and capacity policy, a single transaction writer, validating staged executable paths and declarative launcher registration, syncing the candidate and active pointer to disk, retention/rollback and garbage collection, and managing app processes and persistent data across app and base OS changes. APK's native database belongs inside the candidate so it moves with the generation. This host prototype exercises a flat tree of trusted regular-file fixtures. It establishes no Pi memory bound or SD power-loss guarantee.

For a guest follow-up, APK is worth carrying forward as the reference for repository and dependency tooling. Compare the cost of a positive ownership preflight and a static APK guest port against the restricted manifest using the measured guest footprint. A first-party catalog with only explicit assets may be small enough to justify the reduced format and resolver, provided publication trust and recovery are funded.


## Reproduce

From the #343 checkout:

```sh
cd spike343
bash bootstrap.sh
python3 run.py scratch-repro
python3 summarize.py scratch-repro
fixtures=../../339/build/spike339/fixtures
python3 run.py real-repro --real \
  "$fixtures/v1/optional-cli" "$fixtures/v2/optional-cli" \
  "$fixtures/v1/optional-gui" "$fixtures/v2/optional-gui"
python3 summarize.py real-repro
```

Use fresh output directory names. Requires x86-64 Linux, Python 3, GNU time at `/usr/bin/time`, OpenSSL and bootstrap tools Bash, curl and GNU tar. The runner retains command output, measurements, payload inventories, APK metadata, artifact repositories and one set of full staging trees per fixture cohort. The initial setup attempts are outside the reported sample.

## Measurements

Each row reports median / maximum peak RSS in KiB · median wall seconds · exit code, over five fresh repetitions. GNU time measures the command and on this host reports its maximum RSS, including a waited child when applicable. These are per-command values, not summed process-tree or filesystem-cache memory. Staging-tree copying, inventory hashing and activation happen outside the timed commands. Timings are indicative on a shared, concurrently active host, with 0.01 s reporting resolution. Both backends used local files and a warm host cache was possible.

### Scratch fixtures

APK upgrade peaked at 6,044 KiB and the Python manifest at 20,412 KiB. These host peaks compare the implementations used here. A native manifest implementation could have a different footprint.

| Measured operation | APK | Manifest |
| --- | ---: | ---: |
| publish | 13,360 / 13,432 · 1.11 · 0 | 21,456 / 21,484 · 0.66 · 0 |
| init | 5,376 / 5,376 · 0.01 · 0 | — |
| install-cli-plan | 5,772 / 5,772 · 0.02 · 0 | 18,072 / 18,132 · 0.16 · 0 |
| install-cli-apply | 6,028 / 6,028 · 0.02 · 0 | 19,560 / 19,608 · 0.10 · 0 |
| install-gui-plan | 5,772 / 5,772 · 0.02 · 0 | 18,104 / 18,160 · 0.18 · 0 |
| install-gui-apply | 6,028 / 6,028 · 0.03 · 0 | 19,976 / 19,984 · 0.23 · 0 |
| upgrade-plan | 5,772 / 5,772 · 0.03 · 0 | 18,132 / 18,160 · 0.26 · 0 |
| upgrade-apply | 6,044 / 6,044 · 0.04 · 0 | 20,360 / 20,412 · 0.24 · 0 |
| conflict-plan | 5,772 / 5,772 · 0.02 · 0 | 17,928 / 17,944 · 0.24 · 1 |
| conflict-apply | 5,900 / 5,900 · 0.02 · 1 | 17,912 / 18,012 · 0.22 · 1 |
| unavailable-plan | 5,772 / 5,772 · 0.02 · 1 | 17,920 / 18,024 · 0.20 · 1 |
| unavailable-apply | 5,772 / 5,772 · 0.03 · 1 | 17,936 / 18,032 · 0.24 · 1 |
| remove-cli-plan | 5,772 / 5,772 · 0.02 · 0 | 18,104 / 18,140 · 0.22 · 0 |
| remove-cli-apply | 5,772 / 5,900 · 0.03 · 0 | 18,056 / 18,068 · 0.27 · 0 |
| remove-gui-plan | 5,772 / 5,772 · 0.03 · 0 | 18,112 / 18,160 · 0.17 · 0 |
| remove-gui-apply | 5,772 / 5,772 · 0.06 · 0 | 18,064 / 18,136 · 0.29 · 0 |

| Repository files (bytes) | APK | Manifest |
| --- | ---: | ---: |
| Six artifacts | 8,723,301 | 8,720,484 |
| Initial index | 711 | 1,296 |
| Latest index | 866 | 1,958 |

Installed payload bytes from verified staging trees
- install-cli · 196,609
- install-gui · 4,390,957
- upgrade · 4,390,957
- remove-cli · 4,259,884
- remove-gui · 0

### Shared HATOS fixtures

APK retained its dry-run/apply discrepancy on path collisions. Both backends verified installs, upgrades, removals, the shared dependency and retained v1 rollback. The real upgrade apply used at most 6,048 KiB RSS for APK and 20,224 KiB for the Python manifest fixture. Median apply took 0.19 s and 0.42 s respectively on the host. These timings exclude transfer, generation activation and filesystem durability.

Full real-fixture measurements (`343/spike343/real-shared/summary.md`) · Raw measurements (`343/spike343/real-shared/measurements.csv`) · APK conflict log (`343/spike343/real-shared/evidence/apk-1-conflict-apply.log`)

The following table records the shared-fixture run. Values are median / maximum RSS in KiB, median wall time in seconds, and exit code.

| Measured operation | APK | Manifest |
| --- | ---: | ---: |
| publish | 13,360 / 13,432 · 4.61 · 0 | 21,212 / 21,256 · 1.10 · 0 |
| init | 5,376 / 5,376 · 0.02 · 0 | — |
| install-cli-plan | 5,772 / 5,772 · 0.02 · 0 | 18,048 / 18,148 · 0.18 · 0 |
| install-cli-apply | 6,028 / 6,028 · 0.04 · 0 | 19,796 / 19,804 · 0.23 · 0 |
| install-gui-plan | 5,772 / 5,772 · 0.03 · 0 | 18,080 / 18,156 · 0.15 · 0 |
| install-gui-apply | 6,028 / 6,028 · 0.15 · 0 | 20,084 / 20,176 · 0.42 · 0 |
| upgrade-plan | 5,772 / 5,772 · 0.03 · 0 | 18,060 / 18,088 · 0.21 · 0 |
| upgrade-apply | 6,044 / 6,048 · 0.19 · 0 | 20,144 / 20,224 · 0.42 · 0 |
| conflict-plan | 5,772 / 5,772 · 0.03 · 0 | 17,936 / 18,032 · 0.21 · 1 |
| conflict-apply | 5,900 / 5,900 · 0.03 · 1 | 17,932 / 17,980 · 0.27 · 1 |
| unavailable-plan | 5,772 / 5,772 · 0.03 · 1 | 17,936 / 18,000 · 0.26 · 1 |
| unavailable-apply | 5,772 / 5,772 · 0.04 · 1 | 17,932 / 18,008 · 0.20 · 1 |
| remove-cli-plan | 5,772 / 5,772 · 0.03 · 0 | 18,072 / 18,152 · 0.14 · 0 |
| remove-cli-apply | 5,772 / 5,900 · 0.02 · 0 | 18,024 / 18,056 · 0.31 · 0 |
| remove-gui-plan | 5,772 / 5,772 · 0.02 · 0 | 18,072 / 18,100 · 0.21 · 0 |
| remove-gui-apply | 5,772 / 5,900 · 0.02 · 0 | 18,084 / 18,092 · 0.22 · 0 |

| Repository files (bytes) | APK | Manifest |
| --- | ---: | ---: |
| Six artifacts | 10,692,362 | 11,124,242 |
| Initial index | 714 | 1,296 |
| Latest index | 865 | 1,958 |

Installed payload bytes from verified staging trees
- install-cli · 463,137
- install-gui · 11,168,197
- upgrade · 11,168,197
- remove-cli · 10,770,596
- remove-gui · 0
