# Changelog

All notable changes to this project will be documented in this file.

## [2026.8.25] - 2026-08-25

### <!-- 0 -->🚀 Features

- *(cli)* Add exec command for running binaries with node_modules/.bin in PATH ([952f3d4](https://github.com/binbandit/snpm/commit/952f3d47532403dc801dcde02570d6bc0ab3dee7))
- *(cli)* Add global install support with -g flag ([4e1b1a0](https://github.com/binbandit/snpm/commit/4e1b1a00ad76c9ab6867610d3272110bc078f8d7))
- *(exec)* Add shell mode (-c) and SNPM_PACKAGE_NAME env var ([e652082](https://github.com/binbandit/snpm/commit/e652082e0c84cee6fbb9512e58cc9757f76ac459))
- *(cli)* Add list command with global package support ([84c9d66](https://github.com/binbandit/snpm/commit/84c9d66b35ee9a5edcefe8ef84751716a6f145c5))
- *(global)* Add shell-specific PATH setup hints ([4602e22](https://github.com/binbandit/snpm/commit/4602e2241c62c31ddc155a3a99a0edba1bc26e94))
- *(core)* Add lazy-install staleness detection ([46aaf5f](https://github.com/binbandit/snpm/commit/46aaf5fc32559c6a93a7d0ea7554e52d46880379))
- *(cli)* Integrate lazy-install into run and exec commands ([2c3a9b2](https://github.com/binbandit/snpm/commit/2c3a9b223f12a7fb0998fe0db18c0d0d5caab998))
- Add snpm-switch version manager crate ([1f55d6d](https://github.com/binbandit/snpm/commit/1f55d6df490f83973471a91e8f7ec51f1e38c84a))
- *(cli)* Add patch command for modifying installed packages ([c9ed9e8](https://github.com/binbandit/snpm/commit/c9ed9e82076cb42059add86a9937656ce7aa8a27))
- *(cli)* Add clean command for garbage collection ([8b984b7](https://github.com/binbandit/snpm/commit/8b984b7b51214973bf43302e3c20f9be10266beb))
- *(auth)* Implement npm-compatible login with web and legacy fallback ([a8513e6](https://github.com/binbandit/snpm/commit/a8513e646b4bb921f1ec6e0345ba279adce75b42))
- *(core)* Add offline mode support for dlx command ([e9de5e3](https://github.com/binbandit/snpm/commit/e9de5e34e314b7b2407b4d44f4cb2bbaa21a6c63))
- *(core)* Add audit error variants and auth_scheme_for_url helper ([0dd08f0](https://github.com/binbandit/snpm/commit/0dd08f05c1611683978170d372923e71bbfd5d7d))
- *(core)* Add security audit operation with SARIF support ([acb229c](https://github.com/binbandit/snpm/commit/acb229c1735809d047e14cd6fbe944439e92c931))
- *(cli)* Add `snpm audit` command ([3fa18f6](https://github.com/binbandit/snpm/commit/3fa18f6b55b22c28e7477d731e6bc3031241e11f))
- *(docs-site)* Add static LLM-friendly docs endpoints ([008435e](https://github.com/binbandit/snpm/commit/008435e751de5027b893b2f14052501c5faed406))
- *(switch)* Wire switch into distribution and verify binaries ([9383579](https://github.com/binbandit/snpm/commit/9383579a6b087353a1a32bfa592c045eec2a6a6d))
- *(core)* Add lockfile-based why dependency analysis ([198761a](https://github.com/binbandit/snpm/commit/198761a713023057f62e399027c4855d4475c4fe))
- *(cli)* Add why command with json and depth options ([4c8c1e9](https://github.com/binbandit/snpm/commit/4c8c1e9ef901290705d708fe782270f5ea22847d))
- Add optionalDependencies support to package.json parsing ([5228b4f](https://github.com/binbandit/snpm/commit/5228b4f1e7be512855478cf3fa8dcad5fc630ff4))
- *(cli-switch)* Add version override flags ([147bb39](https://github.com/binbandit/snpm/commit/147bb39608645e961f355de19f127562a2d8aeca))
- *(snpm-cli)* Introduce Script external subcommand to invoke package.json scripts via run with forwarded args ([b8ada28](https://github.com/binbandit/snpm/commit/b8ada288c2c92af23ef43a6cdaee044109c9e95e))
- Add snpm agent skill for AI coding tools ([b578d3d](https://github.com/binbandit/snpm/commit/b578d3db6572cfbd6c3153eaaf121254056884e1))
- Add reflink/CoW support for file linking ([824e714](https://github.com/binbandit/snpm/commit/824e714a0b87add9ac8359e7facecc3353c605ec))
- Add shell completion generation ([65b8f94](https://github.com/binbandit/snpm/commit/65b8f94d56d2d3c7c0afa5e92b0c20584dda66c2))
- Add benchmark suite for install performance ([e72440d](https://github.com/binbandit/snpm/commit/e72440d98f87659e9d1edbd16ca4ad559f3a9764))
- Add store subcommand for cache management ([51f308d](https://github.com/binbandit/snpm/commit/51f308d51d8a407c74065d801f0cbd0abaf1e040))
- Add pack and publish commands ([b483de6](https://github.com/binbandit/snpm/commit/b483de6dd7d9f40112a79edc300d1706cc3a163b))
- Add link and unlink commands ([6a76958](https://github.com/binbandit/snpm/commit/6a769580663844f68245157e21e5932d287682ed))
- Add rebuild command ([034d89d](https://github.com/binbandit/snpm/commit/034d89d6d825dc9bca92d05555223ac913a10fa3))
- Add licenses command ([20c8965](https://github.com/binbandit/snpm/commit/20c89653a34ead60018a057dbc2c071b2ae8b7fb))
- Support Bun-style catalog definitions in package.json workspaces ([eb8122f](https://github.com/binbandit/snpm/commit/eb8122f0aa9e60cf5093c92b50db8d6c22618eb3))
- *(publish)* Add package safety checks ([b17fa0c](https://github.com/binbandit/snpm/commit/b17fa0c484bf6a6b42419b221b28bfaf0bdd3179))
- *(lockfile)* Import pnpm lockfiles for installs ([9aa0449](https://github.com/binbandit/snpm/commit/9aa0449778e68fdba4ae4fce97a8b34aa280a786))
- *(lockfile)* Extend compatible lockfile imports ([06793e3](https://github.com/binbandit/snpm/commit/06793e3ab6cba3807f7f78568dbe31cdec1d840e))
- *(lockfile)* Import bun text lockfiles ([06efe09](https://github.com/binbandit/snpm/commit/06efe09f7bf03f432a0461ac7231aa76f2fcd1c3))
- *(resolve)* Reuse frozen lockfile graph in fix mode ([8d33d96](https://github.com/binbandit/snpm/commit/8d33d967f00a4bbfba5966aaf5d0db508aa5e224))
- *(core)* Refine frozen/install mode and workspace lockfile matching ([01f69ee](https://github.com/binbandit/snpm/commit/01f69ee0813c8e0fd5d2906a2e4d91635efa7253))
- *(lockfile)* Import yarn lockfiles ([c90c295](https://github.com/binbandit/snpm/commit/c90c29561e1e521a806deed473c998c53d07a1c5))
- Add workspace filters and frozen cli controls ([ebe498a](https://github.com/binbandit/snpm/commit/ebe498ab8a191dd6bf3c430eb49589d9f23f4639))
- *(core)* Cache packuments and verified tarballs ([365323f](https://github.com/binbandit/snpm/commit/365323f4f4d08e8856efa8fccad5ad9d13c4b804))
- Improve snpm init package manifest ([cb8beb5](https://github.com/binbandit/snpm/commit/cb8beb5394cfc8ee3a621a282f8d843f7817f068))
- *(core)* Harden package age enforcement ([40c781a](https://github.com/binbandit/snpm/commit/40c781a1934d0f967105ab6591b6e6a3443ec313))
- *(core)* Add node module for nvm-style Node.js version management ([bd3cf27](https://github.com/binbandit/snpm/commit/bd3cf27e553b60bc078e4a9991d1a1291f06e3dc))
- *(cli)* Add snpm node subcommand surface ([0d8e522](https://github.com/binbandit/snpm/commit/0d8e522b73c0c37adff9feba36bf88d568e18730))
- *(run)* Auto-switch active Node version for run/exec/lifecycle scripts ([b0f8811](https://github.com/binbandit/snpm/commit/b0f8811eeb731982658cf3f82e8e6213af011571))
- *(lockfile)* Import npm lockfile v1 by flattening nested tree ([719e16e](https://github.com/binbandit/snpm/commit/719e16e5b0d3c48632967b275a0a177af150d917))
- *(lifecycle)* Add remote side-effects cache (S3/HTTP backend) ([c42d57c](https://github.com/binbandit/snpm/commit/c42d57c67d0bb012a159cdb4a25c01976dcda953))
- Real global installs, peer-aware virtual store, node_modules convergence, and a working install fast path (#3) ([fee4bfc](https://github.com/binbandit/snpm/commit/fee4bfcb2c536af991be36e07f484eba53cf0e61))
- Npm-compat polish — publish-safe workspace specs, save-exact/prefix, outdated/upgrade latest, overrides, ci, and hardening (#4) ([9aa7c66](https://github.com/binbandit/snpm/commit/9aa7c66984c4ee3758429c7bbb2cb738578572f2))
- *(linker)* Write node_modules/.modules.yaml so tools can find the store ([5b279d8](https://github.com/binbandit/snpm/commit/5b279d89a86bde0876371b0e1f92f37f125c8509))
- *(store)* Allow tuning extraction and download concurrency ([4e93048](https://github.com/binbandit/snpm/commit/4e930486ddec4e0a27d4acbd05d0439127f4ee27))

### <!-- 1 -->🐛 Bug Fixes

- *(git)* Include stderr in git command error messages ([d41a4b9](https://github.com/binbandit/snpm/commit/d41a4b987ee0cee1de1a7e65a6f8035705b92f94))
- *(workspace)* Properly link all project dependencies from shared virtual store ([cbd1a52](https://github.com/binbandit/snpm/commit/cbd1a52f66f6d2723e4a00e443260031e5a5314a))
- *(ci)* Ensure CLI version is updated in release binaries ([e62a308](https://github.com/binbandit/snpm/commit/e62a308344cc68049b806615de52dafb6115684d))
- *(linker)* Block bin path traversal from package manifests ([0199588](https://github.com/binbandit/snpm/commit/0199588ac798b8528f3b3a313018700da8dc2057))
- *(store)* Reject tar/local symlink traversal entries ([9d160c9](https://github.com/binbandit/snpm/commit/9d160c9b68543f441fd98d843505d4b0f3ba7868))
- *(switch)* Avoid exit code truncation in delegated process ([8879233](https://github.com/binbandit/snpm/commit/88792337b7007a4372c18bde0f8edc3e81fbd2df))
- Resolve file: protocol paths relative to declaring package ([89ac13b](https://github.com/binbandit/snpm/commit/89ac13bf8c0bacaf983518bf9a4af3641b2afb36))
- Exclude root-level optionalDependencies from resolution to prevent platform errors ([8e1afec](https://github.com/binbandit/snpm/commit/8e1afeca138088f54904f69ab7e1507a6f5469f4))
- Hot scenario must populate store paths to prevent missing package errors ([3827707](https://github.com/binbandit/snpm/commit/382770751de8b42936f9cc595b9d4244195f1578))
- *(semver)* Expand npm hyphen ranges before delegating to semver crate ([16384ea](https://github.com/binbandit/snpm/commit/16384eadabb9a3aadc0b02db7665cd51d6581a82))
- *(semver)* Handle versions with leading zeros like 30.100.00 ([c93820b](https://github.com/binbandit/snpm/commit/c93820b2d8e4fedef4f38f1c8c569bfc7140ff2d))
- Propagate store task errors in workspace install instead of swallowing them ([8481c55](https://github.com/binbandit/snpm/commit/8481c55803ad7392a1779ae12a0ea568e6dedc7f))
- Replace unwrap() with proper error handling in parallel linker code ([f59acd2](https://github.com/binbandit/snpm/commit/f59acd23ac8c608ad1c80cdb10eaca4641ee034f))
- Add Internal error variant to SnpmError ([57049bb](https://github.com/binbandit/snpm/commit/57049bb6961f1d3733043cfc44d49b4aae3d58da))
- Replace process::exit(1) in audit with anyhow::bail ([8232253](https://github.com/binbandit/snpm/commit/82322539057ef763bbda17513a69bb4d8d0fcbda))
- Display full error chain using alternate format {:#} ([da15cd7](https://github.com/binbandit/snpm/commit/da15cd725e7358c7b4a75784a0b6c6062e111b30))
- Run workspace install when upgrading from a workspace subdirectory ([9132d9f](https://github.com/binbandit/snpm/commit/9132d9fa207d3f315773016a8f187798db5fb148))
- Use explicit auth scheme based on env var source instead of heuristic ([4d68383](https://github.com/binbandit/snpm/commit/4d6838313899eb8192282d5dd6973389f96afeef))
- Atomic downloads with completion marker and consistent zip extraction ([c782e29](https://github.com/binbandit/snpm/commit/c782e29f47aa5f52af95e509fef04215238b638f))
- Handle negation prefix in os/cpu platform compatibility checks ([512dba9](https://github.com/binbandit/snpm/commit/512dba9c1b5c026b2d1342038b214e4a0cc346ee))
- Make exec lazy-install consistent with run command ([c458075](https://github.com/binbandit/snpm/commit/c4580756b3f09434bbc66d5fbe40717a1227df00))
- Apply rc files from root to CWD so closest-to-project takes precedence ([4e7f587](https://github.com/binbandit/snpm/commit/4e7f587183acaa6484627dd1fce7465a6e7f0b8f))
- Apply always-auth setting from rc files ([cf2b25f](https://github.com/binbandit/snpm/commit/cf2b25fa6e68a6f006da00f47053d05cd9224ee1))
- Use SHA-256 instead of DefaultHasher for integrity hashing ([b24ef8d](https://github.com/binbandit/snpm/commit/b24ef8d7b2fb0054dc6eea067240ddea06b5b8fe))
- Handle semver edge cases for prerelease x/X, scoped aliases, and v-prefix ([9daad16](https://github.com/binbandit/snpm/commit/9daad1671c67a3c03b476169004e3fe469174440))
- Replace deprecated atty crate with std::io::IsTerminal ([8a16397](https://github.com/binbandit/snpm/commit/8a163976c0acb787509701ab5fb97a26b48c337c))
- Avoid double credential prompt when OTP is required during login ([2780d00](https://github.com/binbandit/snpm/commit/2780d005aa2fdef0ac6b683fe62f559ef586dae4))
- Return error from switch_dir() instead of falling back to relative path ([3d41434](https://github.com/binbandit/snpm/commit/3d41434cad1090c3d839d9c06c9853e2568edad7))
- Add shared HTTP client with timeouts, replacing bare Client::new() ([ae48c3f](https://github.com/binbandit/snpm/commit/ae48c3f2963dd0f71389f2912ac70c38c90913e2))
- Deduplicate parse_spec by reusing the existing public implementation ([87dd133](https://github.com/binbandit/snpm/commit/87dd13305db17fee8910bf9545a64f3e9c9dc618))
- Make --prod and --dev audit flags mutually exclusive ([fc23ddf](https://github.com/binbandit/snpm/commit/fc23ddfb0e5787e51800ab32f983b9256d6920f7))
- Validate lockfile version on read ([ddffcbc](https://github.com/binbandit/snpm/commit/ddffcbcb8d3e2bd3164d7b4153a82eb18de79fa0))
- Guard against division by zero in install summary ([f093c09](https://github.com/binbandit/snpm/commit/f093c093783527c4316337900242369b61109075))
- Add trailing newline to written package.json files ([f74931f](https://github.com/binbandit/snpm/commit/f74931f98154e02737ddbdc6211b864f2adf6f5e))
- Remove redundant format!() inside anyhow!() macro ([10d7527](https://github.com/binbandit/snpm/commit/10d7527ed78383713de9e6b361d299c714fa729c))
- Remove unused reqwest and tracing dependencies from snpm-cli ([bad7171](https://github.com/binbandit/snpm/commit/bad717185ac0797d2a079d04648352cbe0007a04))
- Add error context to all env::current_dir() calls ([f7f829b](https://github.com/binbandit/snpm/commit/f7f829b2aba96e733dc1345db02cead7651ee8a1))
- Use dedicated OtpRequired error variant instead of string matching ([1158d0a](https://github.com/binbandit/snpm/commit/1158d0a35ac036610213578e91d487259c9cf683))
- Warn on bin linking failures instead of silently discarding errors ([4b4ec5d](https://github.com/binbandit/snpm/commit/4b4ec5d1eb01aa41b9aea50b9e2622d5123bd2d4))
- Check stdout is a terminal before emitting ANSI color codes in audit ([a10e9e7](https://github.com/binbandit/snpm/commit/a10e9e7361c8ad5b30e86e14b4f5709132ce0b27))
- Collapse nested if per clippy suggestion in platform.rs ([4a6e9fa](https://github.com/binbandit/snpm/commit/4a6e9fa6012ee04a19e86daa572dbf17375812f4))
- Handle non-standard tarball top-level directory names ([167e94c](https://github.com/binbandit/snpm/commit/167e94c759c9edaf857e63a2cc52bfb07e7858fa))
- *(switch)* Downgrade non-snpm packageManager from hard error to warning ([4254938](https://github.com/binbandit/snpm/commit/4254938b8b1dbf74a71b199d45f06a9b54213528))
- *(linker)* Resolve Node.js module resolution in virtual store ([a3dd5d8](https://github.com/binbandit/snpm/commit/a3dd5d85100c1daf236dcfa05c977e6ce1fb6f34))
- *(bench)* Build and use snpm from source instead of PATH ([ae38fbe](https://github.com/binbandit/snpm/commit/ae38fbe9e5f8d8b593ee4ccd8f9a6f7ab1a36e5f))
- *(snpm-core)* Preserve bin permissions and run root postinstall ([1b137eb](https://github.com/binbandit/snpm/commit/1b137ebd9fbaf16bca93181fa0a324e1cd8868af))
- *(lifecycle)* Add node_modules bin to install script path ([424540a](https://github.com/binbandit/snpm/commit/424540a7dfbc3d22643a5a88a1ed45f61eb932a8))
- *(cli)* Tighten add flag conflicts and document allowlist scripts ([f68eb00](https://github.com/binbandit/snpm/commit/f68eb000396a65bdf1c31469b67bb90fd4940f2a))
- Improve workspace and local dependency compatibility ([bf7cdf0](https://github.com/binbandit/snpm/commit/bf7cdf021db89cd7ab75467cb1c3612ac3590b11))
- Support yarn patch and portal protocols ([0093e1b](https://github.com/binbandit/snpm/commit/0093e1ba93675b1cd0c281ea9b9d83ea7ac06ad6))
- *(audit)* Use npm bulk advisory endpoint ([c5d6e4a](https://github.com/binbandit/snpm/commit/c5d6e4ad22024ebed427a19590debc2b89bcabe3))
- Complete install state snapshot support ([736bda9](https://github.com/binbandit/snpm/commit/736bda9be8c3834531a4b498b5962a7f00ab6891))
- *(snpm-core)* Preserve copy backend semantics ([2801467](https://github.com/binbandit/snpm/commit/2801467128a2ac6c103c2e355e2342f1b7208fe7))
- *(core)* Detect stale package layouts during install ([4958abb](https://github.com/binbandit/snpm/commit/4958abb160e7e735b69e29ee07fa728f0a884a56))
- Localize unsafe virtual store packages ([b2744f4](https://github.com/binbandit/snpm/commit/b2744f4f60737a46564bad323d823d2051dd7d98))
- Bound store materialization concurrency ([043a880](https://github.com/binbandit/snpm/commit/043a88042f938f8ad812c98a3216baa032327ae8))
- *(core)* Honor libc platform constraints ([f8ec85b](https://github.com/binbandit/snpm/commit/f8ec85b758593a87e58a556ff70add4b784084f9))
- *(security)* Scope tarball auth to announcing registry origin ([9a4bd18](https://github.com/binbandit/snpm/commit/9a4bd18fdd1d23c7c1f75a0f3e91af9b0d15a745))
- *(store)* Finalize extracted package via atomic rename ([6265d06](https://github.com/binbandit/snpm/commit/6265d06cf0e197d422d7fce17721cb7f390682d1))
- *(security)* Refuse tarball auth on http scheme downgrade ([eb417bc](https://github.com/binbandit/snpm/commit/eb417bcaa768cfa37b8d2bd5f7307eef1a41885f))
- *(store)* Handle non-directory destinations in atomic finalize ([b7c22f9](https://github.com/binbandit/snpm/commit/b7c22f9e97433995f940fec329797a1e1b0c5dd9))
- *(registry)* Surface clear error on 304 with no cached metadata ([2d9048c](https://github.com/binbandit/snpm/commit/2d9048c9c7265037eb1025f065988f518ab833c0))
- *(lifecycle)* Prepend package's own bins to script PATH ([4979508](https://github.com/binbandit/snpm/commit/4979508c4837e9dbcb795a4f71ca3ce0303d7804))
- *(lifecycle)* Partition side-effects cache by Node major ([bc65309](https://github.com/binbandit/snpm/commit/bc65309927f4f18c95d960c391cc2d3241ba35f5))
- *(resolve)* Treat npm:<bare-name> alias as latest tag, not range ([bf20317](https://github.com/binbandit/snpm/commit/bf2031764c2f5c9f073606caa42b069a02b761c4))
- *(linker)* Retry symlink + clear destination on EEXIST race ([7bfa6a9](https://github.com/binbandit/snpm/commit/7bfa6a93f977a32ca04e941fae95511ae0dadc4a))
- *(linker)* Populate .bin/ for virtual-store sibling deps ([ffde739](https://github.com/binbandit/snpm/commit/ffde73913e73336391c31dd42d943d67a4db8cad))
- *(linker)* Don't trust has_bin=false from yarn lockfile imports ([546d62c](https://github.com/binbandit/snpm/commit/546d62cc133e64d07031c629ec45432e712e6bd2))
- *(lifecycle)* Order postinstall scripts topologically by deps ([c5b5a9f](https://github.com/binbandit/snpm/commit/c5b5a9fc98a7ccbd0c64a25bdbdbfdfd1dca8e7b))
- *(lifecycle)* Expose sibling-dep .bin/ on PATH for virtual-store scripts ([5db896b](https://github.com/binbandit/snpm/commit/5db896bf87939842084b52611dd04645e271c38f))
- *(benchmarks)* Make cold and warm scenarios measure what they claim ([666aba8](https://github.com/binbandit/snpm/commit/666aba89d048fcc8ce594a75ece55b66538a157a))
- *(benchmarks)* Give each package manager its own project directory ([e79c711](https://github.com/binbandit/snpm/commit/e79c7114db356ba735522cf32865a8f784e44e65))
- *(benchmarks)* Time the install, not the teardown ([b38c2a6](https://github.com/binbandit/snpm/commit/b38c2a6d60cfdffcd20f7b698a79de66c38f3251))

### <!-- 2 -->♻️ Refactor

- *(linker)* Remove unused import ([4acf3d3](https://github.com/binbandit/snpm/commit/4acf3d343dba4d6af685fabf7744e6d646323972))
- *(cli-core)* Simplify workspace handling ([d93c4fc](https://github.com/binbandit/snpm/commit/d93c4fc95f4b82bef7964241f2d73bbf288205d0))
- Align code with coding policy ([1608cc3](https://github.com/binbandit/snpm/commit/1608cc3b974f51f8969a97099990f0bf126918c2))
- *(snpm-semver)* Split range parser and version helpers ([a296caa](https://github.com/binbandit/snpm/commit/a296caa749de3c99f2563a1c2b9416f76e44414f))
- *(snpm-switch)* Modularize runtime and version management ([a5eb253](https://github.com/binbandit/snpm/commit/a5eb253dd0545285bc7aecbd09b6f180168bebae))
- *(snpm-core)* Reorganize modules by responsibility ([f2cb9f4](https://github.com/binbandit/snpm/commit/f2cb9f4f389d731303ca06dcf2f94f9fe6d36f15))
- *(snpm-cli)* Split command handlers by concern ([b400705](https://github.com/binbandit/snpm/commit/b4007053c8f00cdc9d61da3292aadd07f13cd87a))
- Replace runtime panic paths with recoverable errors ([b6bca66](https://github.com/binbandit/snpm/commit/b6bca669c62a07b66762147a741c0983544bdb10))

### <!-- 3 -->📚 Documentation

- *(roadmap)* Update to reflect all implemented features ([87f07fc](https://github.com/binbandit/snpm/commit/87f07fcec8599f79744680cd302f83d1ce854798))
- *(cli)* Add missing commands documentation ([ff8ccc0](https://github.com/binbandit/snpm/commit/ff8ccc03b06639a0953147c782e81add7281246c))
- *(config)* Fix environment variable names ([490c104](https://github.com/binbandit/snpm/commit/490c104cab604c8e1d74a0f076f0b1cce9798425))
- *(usage)* Fix global store location references ([b753220](https://github.com/binbandit/snpm/commit/b7532202b6af2451ff024a15e4bdb348702025f8))
- *(protocols)* Add workspace and catalog protocol documentation ([3eb180f](https://github.com/binbandit/snpm/commit/3eb180ff95c304409f2489bb87d4d33f8d127b1a))
- Update status and feature list for launch ([638d3e9](https://github.com/binbandit/snpm/commit/638d3e9a75c2f5b6e3b89a15ec5e226962dac8ca))
- *(agents)* Update architecture and roadmap sections ([edbaa82](https://github.com/binbandit/snpm/commit/edbaa82cef1c1dccd2d3c953f5d4bc8a7dc19bc9))
- *(readme)* Polish for launch ([cc11999](https://github.com/binbandit/snpm/commit/cc11999f5a2e82ba8dec6814db77b2eedfbbfa0d))
- *(readme)* Restructure for clarity ([0906993](https://github.com/binbandit/snpm/commit/0906993c200626b028e3752737cce56407a78851))
- *(readme)* Reposition as pnpm alternative in active development ([9b6d8d6](https://github.com/binbandit/snpm/commit/9b6d8d6e4ba34ccb88be289e8b5f1c2b89538f2a))
- Add CONTRIBUTING.md with development philosophy ([1e080e9](https://github.com/binbandit/snpm/commit/1e080e95c6d8faf663077b4a5eba5b5cbf28ac50))
- *(agents)* Rewrite AGENTS.md with updated project snapshot and build principles ([fec72ac](https://github.com/binbandit/snpm/commit/fec72ac4b29e52adb85d1eb0170cbd437bd1e3e0))
- *(agents)* Add AI assistant.md containing reference to AGENTS.md ([01a680f](https://github.com/binbandit/snpm/commit/01a680f2e8bc94b6d81ba5f5424c29432c348a44))
- Add agent skill installation instructions to README ([d05f0c1](https://github.com/binbandit/snpm/commit/d05f0c1b0686c7b60aea91b0a464fd88c3e73bbf))
- *(agents)* Refresh command and lifecycle guidance ([6a94e11](https://github.com/binbandit/snpm/commit/6a94e118483f0f5815cfd8b65de87726dc92c6ed))
- Refresh AGENTS.md for current snpm implementation ([ab9b6e8](https://github.com/binbandit/snpm/commit/ab9b6e8f2078558a00d5d2e49c7b23f1b04e476a))
- *(skills)* Document lockfile mode flags ([62a3660](https://github.com/binbandit/snpm/commit/62a36606a08ff747ae49d809b6126f441b64be8b))
- Refresh readme current state ([2738983](https://github.com/binbandit/snpm/commit/2738983edac2436fb0f07e41d4831d0282804cd3))
- *(node)* Document Node.js version manager and integration ([66a3b39](https://github.com/binbandit/snpm/commit/66a3b39862841fc92ce49e32284c5c1f7a26343c))
- *(site)* Rewrite content pages for current CLI surface ([96e7b72](https://github.com/binbandit/snpm/commit/96e7b72ff0e495b2ca141dc533e7450502cbbfd3))
- *(site)* Add pages for publishing, patch, audit, store, and node ([4eb7c65](https://github.com/binbandit/snpm/commit/4eb7c6548eca33e3f44109153b92060565bb2b2e))
- *(site)* Refresh landing page UI and bump version chips ([4e2d703](https://github.com/binbandit/snpm/commit/4e2d703aa8131e0f258008e28a98397255ec34a5))
- Point package metadata at snpm.io ([6147354](https://github.com/binbandit/snpm/commit/61473546686b81f3b31a2c1e23f5b40cafdd58ed))
- Record .modules.yaml and why vite stays project-local ([34cb31e](https://github.com/binbandit/snpm/commit/34cb31e9122e77e363dfb2074048dd385d0e539b))

### <!-- 4 -->⚡ Performance

- *(linker)* Optimize warm cache installs with symlink validation ([d6c7d66](https://github.com/binbandit/snpm/commit/d6c7d6656131a6761876c416a3dc4baf8d31ba75))
- Skip linking packages that already exist in virtual store ([9ea8813](https://github.com/binbandit/snpm/commit/9ea88135d2f6a21d0f0d7895bf6fed554584fe22))
- Optimize linking with marker files and directory symlinks ([6c8e951](https://github.com/binbandit/snpm/commit/6c8e951dd0a623e8f84720c29e52ad940b96ed5b))
- Skip manifest parsing and metadata reads for Hot scenario ([dc3f30f](https://github.com/binbandit/snpm/commit/dc3f30f81e2cc70fdc45e7a244e15b28e6759bab))
- Optimize warm install path (~34% faster) ([76ed502](https://github.com/binbandit/snpm/commit/76ed5026e4fc294ed73dde8c709e8c913bc70adb))
- Enable release profile optimizations ([c336096](https://github.com/binbandit/snpm/commit/c336096bd3e0b52b0d4c2549ca75c5cd79a8c756))
- Share single HTTP client across install pipeline ([58af2fb](https://github.com/binbandit/snpm/commit/58af2fb3ea4fb2ad00af130ea9f85ed469f32a52))
- Add HTTP conditional request caching for registry metadata ([75d5470](https://github.com/binbandit/snpm/commit/75d547064bf80bc0246efe0c4539d386d51effc5))
- Stream tarball download with inline integrity hashing ([f3b162f](https://github.com/binbandit/snpm/commit/f3b162f0badedfcb08303b9a894882f7c2e22727))
- Optimize resolver, store, and linker for install performance ([5a916ef](https://github.com/binbandit/snpm/commit/5a916efe1ad62aa6e42ef5ee6fe8b7b9d67239fb))
- *(linker)* Speed up linking and CLI alloc ([4393647](https://github.com/binbandit/snpm/commit/4393647bc1e91911c629d3d20456454fdce078a6))
- Reuse shared virtual store for warm installs ([402568b](https://github.com/binbandit/snpm/commit/402568b493e327589d514dd20ee2477fcff25198))
- Cache install layouts and dependency side effects ([8c0846c](https://github.com/binbandit/snpm/commit/8c0846c15bc810978d52ecda95c52e3aaa3c6272))
- Reuse bin metadata during linking ([7952f71](https://github.com/binbandit/snpm/commit/7952f71f7f22dc61eb1b81dee4abe14c319c98c4))
- Persist install metadata for cache reuse ([da7d11e](https://github.com/binbandit/snpm/commit/da7d11e24c5f280fb76c82d39aa44689d2ab0353))
- Unlock workspace hot installs ([92c5b25](https://github.com/binbandit/snpm/commit/92c5b25faf68ee3e4d2f02e2a2e511e86b404714))
- Consolidate install state snapshots ([a17bdd5](https://github.com/binbandit/snpm/commit/a17bdd5fe7b1ecc508424a0c6f5022448be760dc))
- *(snpm-core)* Add bun-style package import fallbacks ([383fa07](https://github.com/binbandit/snpm/commit/383fa07df7f0ebd28b93d60ee78b38e42331e604))
- Speed up cold extraction ([b5faafd](https://github.com/binbandit/snpm/commit/b5faafd720950cce9c837e58de34ad0b65bd1105))
- *(core)* Prefetch registry metadata during resolution ([6c04ed8](https://github.com/binbandit/snpm/commit/6c04ed84d408fad0ee7cac06f19da18b0642ce5e))
- *(core)* Speed lazy install staleness checks ([3e4f189](https://github.com/binbandit/snpm/commit/3e4f189329e3dabd8bb0920a895b157e4ca43158))
- *(store)* Stream tarball extraction concurrently with download ([58df4b3](https://github.com/binbandit/snpm/commit/58df4b37b1d4a5e5c3a796019f6f51e7200461da))
- *(store)* Preallocate tarball cache file and buffer disk reads ([fd2afdb](https://github.com/binbandit/snpm/commit/fd2afdb251e9c5e1dc0ab63f1632167b3a955749))
- *(lockfile)* Add bincode sidecar for fast loads ([2d8d848](https://github.com/binbandit/snpm/commit/2d8d8488a53f17a48b91afcb24b725288d47d24d))
- *(lifecycle)* Run dependency scripts in parallel ([d45b8ce](https://github.com/binbandit/snpm/commit/d45b8ce0049ac7f27e14f8aa3b38b21c10f03c56))
- *(store)* Revert tarball streaming in favor of buffered download ([8d1e309](https://github.com/binbandit/snpm/commit/8d1e3098edf6284a3c563373cf1688d17340de06))
- *(store)* Raise extract concurrency cap from 8 to 32 ([ababdbf](https://github.com/binbandit/snpm/commit/ababdbf2172a48615b068acf1db8f820b25b4954))
- *(store)* Collapse per-package extraction into one blocking task ([f61bd09](https://github.com/binbandit/snpm/commit/f61bd09fae419352d80d47b3af51dec382f90038))
- *(linker)* Skip wasted ENOENT cleanup in cold-path slots ([3ba40fd](https://github.com/binbandit/snpm/commit/3ba40fd4b20814a107f3c89b0cdedd11c4646682))
- *(store)* Extract directly to final dir on cold path; drop set_len no-op ([c8753d6](https://github.com/binbandit/snpm/commit/c8753d61dc6e620d49af86e34c460b2179aaee60))
- *(linker)* Fold materialize + dep-link into one par_iter per package ([fcefab5](https://github.com/binbandit/snpm/commit/fcefab5ec1b4f792399e94f67898457347498d17))
- *(linker)* Drop .snpm_linked marker, use metadata file as the warm hit ([16b1234](https://github.com/binbandit/snpm/commit/16b1234d4f8f1e77df97178bbfafdd543a76845e))
- *(store)* Memoize parsed package metadata ([f522c43](https://github.com/binbandit/snpm/commit/f522c436eb89a99d6837abb46998fb2b99a19c15))
- *(http)* Harden client and add retry-with-jitter ([223a4dd](https://github.com/binbandit/snpm/commit/223a4ddff8ce2c6fd99f85e176b84b7ae448fb8e))
- *(linker)* Memoize reflink/hardlink capability per fs pair ([32cae13](https://github.com/binbandit/snpm/commit/32cae13e06911032e569e9d96c4ace5be7092464))
- *(linker)* Fast-path the reflink memo when no failure observed ([e0c3a9b](https://github.com/binbandit/snpm/commit/e0c3a9b081ae129d427691003b7b48ab46505174))

### <!-- 5 -->🎨 Styling

- Format code with cargo fmt ([d4dbf3c](https://github.com/binbandit/snpm/commit/d4dbf3c2826317c46cdacdcc77ddd07e7239fd81))
- Fix formatting and clippy warnings ([9bbe9ae](https://github.com/binbandit/snpm/commit/9bbe9aef6895f83afbb8c8cfec12afc2f10b26e2))
- *(core)* Apply cargo fmt to cache and dlx modules ([2a6151f](https://github.com/binbandit/snpm/commit/2a6151f4da4d0688f5c11132e6389be6c5c56b0d))
- Run cargo fmt on install operations ([7729412](https://github.com/binbandit/snpm/commit/772941278e8d3b1beceb802827f9ae5c9bbd13c3))
- Run cargo fmt ([3af6e39](https://github.com/binbandit/snpm/commit/3af6e39c36b5f2ce025ce106e061492d36176657))
- Apply cargo fmt formatting ([eac54e5](https://github.com/binbandit/snpm/commit/eac54e57e275607f2f6b13a0e64e63ddd50ebf91))
- Format code with cargo fmt ([e17ed42](https://github.com/binbandit/snpm/commit/e17ed42d4040cfbf1a83a684dd2832f8deca4206))
- *(cli)* Format multicall rewrite test ([61e826b](https://github.com/binbandit/snpm/commit/61e826bffe0944bd5485a2e688b0edf00ba98f65))

### <!-- 6 -->✅ Testing

- Add unit tests across core modules ([277b878](https://github.com/binbandit/snpm/commit/277b878f013c18367f6c78c2d97ddf7f861b0bb8))
- Expand unit test coverage across remaining modules ([4ac189c](https://github.com/binbandit/snpm/commit/4ac189cb956a62c9aa2da13b859447427f6e8ba5))
- *(install)* Expand frozen/fix mode lockfile coverage ([5c921cc](https://github.com/binbandit/snpm/commit/5c921cc26800e24e3b3b6d063b3cc1befc175f33))
- Cover workspace install state ([e72d211](https://github.com/binbandit/snpm/commit/e72d2117c3a722640126e4e27ae0ea3c64536cae))
- *(core)* Isolate frozen lockfile CI defaults ([eb155b0](https://github.com/binbandit/snpm/commit/eb155b0d3a4063c725a457553bbc42ff933906d5))
- *(store)* Cover streaming-extract error paths; truncate cached blob to actual size ([1f82c21](https://github.com/binbandit/snpm/commit/1f82c21ea31c34891f751e919bf30994cb4e09d1))
- *(lockfile)* Cover sidecar invalidation and round-trip edge cases ([43a34e5](https://github.com/binbandit/snpm/commit/43a34e51f6c0ce8aabc142eb739c45d303640123))
- *(lifecycle)* Cover empty / blocked / mixed / failure paths ([e0a1f4d](https://github.com/binbandit/snpm/commit/e0a1f4d1560968ed16186d2eda84f3f6b65d2e3a))

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(release)* Bump version to 2026.1.16 [skip ci] ([8ef7845](https://github.com/binbandit/snpm/commit/8ef7845ee6ff5db6b2e6eeeeef613a718d723bde))
- *(release)* Bump version to 2026.1.30 [skip ci] ([4f084de](https://github.com/binbandit/snpm/commit/4f084decc11cb7de05a36e49eb8347384d7bf96d))
- *(release)* Merge 2026.1.30 release [skip ci] ([a8c104b](https://github.com/binbandit/snpm/commit/a8c104b6f725db071577f16239af398a656e1b08))
- *(npm-package)* Fix license and sync version ([54e7b80](https://github.com/binbandit/snpm/commit/54e7b80819b17853fbd0fe1ed6f8b04596e63bf1))
- *(release)* Bump version to 2026.2.1 [skip ci] ([a2a1d3f](https://github.com/binbandit/snpm/commit/a2a1d3fe5267be9e79cf465c06d55e4127e05e8a))
- *(release)* Merge 2026.2.1 release [skip ci] ([b7b060e](https://github.com/binbandit/snpm/commit/b7b060e6cd93b75a776b2aad6451f02e34ea2be5))
- *(release)* Bump version to 2026.2.2 [skip ci] ([f848a17](https://github.com/binbandit/snpm/commit/f848a17578a31d298ab65f7a5f313ecf77f03f8f))
- *(release)* Merge 2026.2.2 release [skip ci] ([3385e93](https://github.com/binbandit/snpm/commit/3385e93b9a568051651b5d24e35320a32505dc7c))
- *(release)* Bump version to 2026.2.3 [skip ci] ([f06bacb](https://github.com/binbandit/snpm/commit/f06bacb81355796dff9f4d1a4c63f47424ce7eff))
- *(release)* Merge 2026.2.3 release [skip ci] ([66d6e29](https://github.com/binbandit/snpm/commit/66d6e29be53f2d958752b3eba7d4a5d990702e46))
- *(release)* Bump version to 2026.2.4 [skip ci] ([36bc4a2](https://github.com/binbandit/snpm/commit/36bc4a276deb8905cfe279b815491eab55a4b131))
- *(release)* Merge 2026.2.4 release [skip ci] ([e8356d2](https://github.com/binbandit/snpm/commit/e8356d285f7355f4a4faeee9ac87df7ed34cffb3))
- *(release)* Bump version to 2026.2.5 [skip ci] ([86566f7](https://github.com/binbandit/snpm/commit/86566f7d9cb4fe218bcabe961e4420fc128f52a8))
- *(release)* Merge 2026.2.5 release [skip ci] ([f6105df](https://github.com/binbandit/snpm/commit/f6105df6702bfd5348dffbae4ae9849cf9ff18b8))
- *(release)* Bump version to 2026.2.6 [skip ci] ([b88d6cc](https://github.com/binbandit/snpm/commit/b88d6ccaf286d8f795fe0c819129b08627176ea6))
- *(release)* Merge 2026.2.6 release [skip ci] ([ca52563](https://github.com/binbandit/snpm/commit/ca525633a7c9b0f1975457dfa8b1d86394d8353e))
- *(release)* Bump version to 2026.2.7 [skip ci] ([1b3e4fe](https://github.com/binbandit/snpm/commit/1b3e4feb3bcd926a3a300bdf2b097218af13d876))
- *(release)* Merge 2026.2.7 release [skip ci] ([2b21c63](https://github.com/binbandit/snpm/commit/2b21c63ece540ad858c142128bbc701f51a9eba2))
- *(release)* Bump version to 2026.2.8 [skip ci] ([8f105ce](https://github.com/binbandit/snpm/commit/8f105ce7fdb137ce60e7831173d5e642136dd6e0))
- *(release)* Merge 2026.2.8 release [skip ci] ([03051eb](https://github.com/binbandit/snpm/commit/03051ebfaa40906b70724d172cb4d5b6f5bb0422))
- *(release)* Bump version to 2026.2.9 [skip ci] ([0ca5550](https://github.com/binbandit/snpm/commit/0ca555020bf678142849d5d4a4d81edd39158e6b))
- *(release)* Merge 2026.2.9 release [skip ci] ([5a2403c](https://github.com/binbandit/snpm/commit/5a2403ca438d2729e91a930e158bb905325d3cff))
- *(release)* Bump version to 2026.2.10 [skip ci] ([1293448](https://github.com/binbandit/snpm/commit/12934488e7e2fdfd6f19de95ecd37f880287eee3))
- *(release)* Merge 2026.2.10 release [skip ci] ([50605e2](https://github.com/binbandit/snpm/commit/50605e21594ac5467f0d9055f7c08ae2edadee6b))
- *(release)* Bump version to 2026.2.11 [skip ci] ([d3c825b](https://github.com/binbandit/snpm/commit/d3c825bf19a60e70a379dd1638f118df8e18a9e9))
- *(release)* Merge 2026.2.11 release [skip ci] ([ca85b85](https://github.com/binbandit/snpm/commit/ca85b8537ece34e07441cd513ce1167a314b29f5))
- *(release)* Bump version to 2026.2.12 [skip ci] ([9a1f70b](https://github.com/binbandit/snpm/commit/9a1f70b4b5a3ac8a7e37474f9afb75bbffcd5b29))
- *(release)* Merge 2026.2.12 release [skip ci] ([dfd7163](https://github.com/binbandit/snpm/commit/dfd71633fbd1a88682f9b828e22f175d6240b323))
- *(release)* Bump version to 2026.2.13 [skip ci] ([c83643b](https://github.com/binbandit/snpm/commit/c83643b95f51a4f1fab9ad48a11cfa44ccd563b8))
- *(release)* Merge 2026.2.13 release [skip ci] ([bc4fd64](https://github.com/binbandit/snpm/commit/bc4fd641398c22d22eebdcbfd9282a4d3a86b69d))
- *(release)* Bump version to 2026.2.14 [skip ci] ([b59b740](https://github.com/binbandit/snpm/commit/b59b740bc10966ff52371d867f50f800c3843fd4))
- *(release)* Merge 2026.2.14 release [skip ci] ([f6c8b7e](https://github.com/binbandit/snpm/commit/f6c8b7e3a01e32efe993a8b9e60c858a777b67a2))
- *(release)* Bump version to 2026.2.15 [skip ci] ([0770d4c](https://github.com/binbandit/snpm/commit/0770d4ca3a2f4b2ff8f7cdc451988a8a139e2edc))
- *(release)* Merge 2026.2.15 release [skip ci] ([2632f35](https://github.com/binbandit/snpm/commit/2632f35663d49f1365a71b9c703228ed4a3c0b58))
- *(release)* Bump version to 2026.2.16 [skip ci] ([4be2770](https://github.com/binbandit/snpm/commit/4be27708f9734191bc9928f2d23d4462e72e6bc4))
- *(release)* Merge 2026.2.16 release [skip ci] ([864b1b5](https://github.com/binbandit/snpm/commit/864b1b5518b273871576050433694c17533d211d))
- *(release)* Bump version to 2026.2.17 [skip ci] ([4a1501f](https://github.com/binbandit/snpm/commit/4a1501f72a68e05fee3dffaeb2c0a451e20015c6))
- *(release)* Merge 2026.2.17 release [skip ci] ([d33103b](https://github.com/binbandit/snpm/commit/d33103bd51897ae97e92ebef9cae668ead0077df))
- *(release)* Bump version to 2026.2.18 [skip ci] ([c74ea69](https://github.com/binbandit/snpm/commit/c74ea69f8ead53a4bd20024b5aeb17c0bda6c670))
- *(release)* Merge 2026.2.18 release [skip ci] ([901c027](https://github.com/binbandit/snpm/commit/901c0270a6913a46e2db2a86431e9762add86bd6))
- *(release)* Bump version to 2026.2.19 [skip ci] ([50557d8](https://github.com/binbandit/snpm/commit/50557d8abb0748cbcad14acff5caea5d3779056f))
- *(release)* Merge 2026.2.19 release [skip ci] ([133cfa8](https://github.com/binbandit/snpm/commit/133cfa896b75cfdf832500ff4f0895dde8ebfd5f))
- *(release)* Bump version to 2026.2.20 [skip ci] ([873df6a](https://github.com/binbandit/snpm/commit/873df6a105e397995af1899f1e76f2e9f747f09a))
- *(release)* Merge 2026.2.20 release [skip ci] ([7d06a7e](https://github.com/binbandit/snpm/commit/7d06a7e0df11554b878385e27bea7ff5d8acbea9))
- *(release)* Bump version to 2026.2.21 [skip ci] ([5f49621](https://github.com/binbandit/snpm/commit/5f496217f8167cdd208cfb604fb157c0beed2d9c))
- *(release)* Merge 2026.2.21 release [skip ci] ([2ae7ab2](https://github.com/binbandit/snpm/commit/2ae7ab25fa4dc4a7f6c44856419b7a55e0c44417))
- *(release)* Bump version to 2026.2.22 [skip ci] ([5e04043](https://github.com/binbandit/snpm/commit/5e040436420724b44db408401fc686fecc93d768))
- *(release)* Merge 2026.2.22 release [skip ci] ([446dd7a](https://github.com/binbandit/snpm/commit/446dd7a19337da8e79cf7a144f1dc91b0044e723))
- *(npm)* Bump version to 2026.2.1 ([e85435f](https://github.com/binbandit/snpm/commit/e85435f75b62047d474f24a4ec0d526b83c2bfd6))
- *(docs-site)* Refresh deps and keep homepage version current ([8abdc68](https://github.com/binbandit/snpm/commit/8abdc68b8b8bece991b406e109628e3fe4ae0236))
- *(release)* Bump npm package version ([f6af9ec](https://github.com/binbandit/snpm/commit/f6af9ec59dc5963cce93cd93f7128dc38ac66b21))
- *(release)* Bump version to 2026.2.26 [skip ci] ([60baaf4](https://github.com/binbandit/snpm/commit/60baaf4b12cc0be6689ab826c08a2f25f4bf3fcf))
- *(release)* Merge 2026.2.26 release [skip ci] ([0d14c59](https://github.com/binbandit/snpm/commit/0d14c59ee5462f1a50bff5f4f7b616eec1a64629))
- *(release)* Bump version to 2026.2.27 [skip ci] ([91d86ea](https://github.com/binbandit/snpm/commit/91d86eaddad8fce8751a3362136852657260e43c))
- *(release)* Merge 2026.2.27 release [skip ci] ([9054f6d](https://github.com/binbandit/snpm/commit/9054f6d0ed8387ad2c864f9d4ad65ad6aa85ea4b))
- *(release)* Bump version to 2026.2.28 [skip ci] ([709fa37](https://github.com/binbandit/snpm/commit/709fa3782b0dff0a495d8dd8376e32ab8e17a28f))
- *(release)* Merge 2026.2.28 release [skip ci] ([ca211e5](https://github.com/binbandit/snpm/commit/ca211e53d7d671ab621a3f87c7127043774d41df))
- *(release)* Bump version to 2026.3.1 [skip ci] ([5210fe5](https://github.com/binbandit/snpm/commit/5210fe5158398fb5fbedd83c3fb722dc03a4aacf))
- *(release)* Merge 2026.3.1 release [skip ci] ([64b4f0f](https://github.com/binbandit/snpm/commit/64b4f0f50ac19f2a582435129f3262600dcc0cc0))
- *(release)* Bump version to 2026.3.2 [skip ci] ([a504635](https://github.com/binbandit/snpm/commit/a50463560f0f378b5f4838cdb85bd1b7b3f8ecfe))
- *(release)* Merge 2026.3.2 release [skip ci] ([c1d101d](https://github.com/binbandit/snpm/commit/c1d101db8cadcfe1388766c694667b77c4a7f0a6))
- *(release)* Bump version to 2026.3.3 [skip ci] ([3ca780b](https://github.com/binbandit/snpm/commit/3ca780b23393a5c7bdb4e035468945060ae0d17b))
- *(release)* Merge 2026.3.3 release [skip ci] ([b9635e1](https://github.com/binbandit/snpm/commit/b9635e14c95edc637d9a435bb597d1f13b45ebb9))
- *(release)* Bump version to 2026.3.4 [skip ci] ([edc8f2e](https://github.com/binbandit/snpm/commit/edc8f2ed318e67f0dceac09e22d791906dc19c73))
- *(release)* Merge 2026.3.4 release [skip ci] ([3b01b87](https://github.com/binbandit/snpm/commit/3b01b876f9990ca525b9faa0c9486e11b0f9baf1))
- *(release)* Bump version to 2026.3.5 [skip ci] ([ae80a38](https://github.com/binbandit/snpm/commit/ae80a38f8a8a6b7e8b97b39822d289f8f60e7b73))
- *(release)* Merge 2026.3.5 release [skip ci] ([0cd3e48](https://github.com/binbandit/snpm/commit/0cd3e48e7d47ee0557d3164c195ad41728562d67))
- *(release)* Bump version to 2026.3.6 [skip ci] ([4a2e11e](https://github.com/binbandit/snpm/commit/4a2e11e817295738a743d542d51e2c2ca3bb0ef0))
- *(release)* Merge 2026.3.6 release [skip ci] ([95a5442](https://github.com/binbandit/snpm/commit/95a54425247e39087d9a2c8b6e80f2355f6f1108))
- *(release)* Bump version to 2026.3.7 [skip ci] ([4ef9db4](https://github.com/binbandit/snpm/commit/4ef9db4e010af3f0f5a64ed916a5d7b2731c5bd6))
- *(release)* Merge 2026.3.7 release [skip ci] ([5aa97ff](https://github.com/binbandit/snpm/commit/5aa97ff1c49beab32adb952fee4b3d66c7b5c258))
- *(release)* Bump version to 2026.3.8 [skip ci] ([c44a15b](https://github.com/binbandit/snpm/commit/c44a15b907af54a6c5ea60cd5b8315e6cab066f6))
- *(release)* Merge 2026.3.8 release [skip ci] ([d7ddd9d](https://github.com/binbandit/snpm/commit/d7ddd9d82a4a9c2305560e8769aaa7b490ca2a1e))
- *(release)* Bump version to 2026.3.9 [skip ci] ([6cb3b13](https://github.com/binbandit/snpm/commit/6cb3b13a1c25fcb327002b8a140f7c7b5b19ba2a))
- *(release)* Merge 2026.3.9 release [skip ci] ([7f7f2ae](https://github.com/binbandit/snpm/commit/7f7f2ae5ae0fcf23272af71801063201a9a9f9eb))
- *(release)* Bump version to 2026.3.10 [skip ci] ([15b607e](https://github.com/binbandit/snpm/commit/15b607e9719cf17bfec010a7752f79ae399c44f0))
- *(release)* Merge 2026.3.10 release [skip ci] ([3b49104](https://github.com/binbandit/snpm/commit/3b4910470d93eaf450ffbcfccb98de084e9eed95))
- *(release)* Bump version to 2026.3.11 [skip ci] ([2f6e270](https://github.com/binbandit/snpm/commit/2f6e270a96c6baf540f0095d7e24be8f0f72f5b3))
- *(release)* Merge 2026.3.11 release [skip ci] ([01c6b5c](https://github.com/binbandit/snpm/commit/01c6b5c0c398a7347a0db4afcb714ed852cd17b6))
- *(release)* Bump version to 2026.3.12 [skip ci] ([15a3a00](https://github.com/binbandit/snpm/commit/15a3a0097375bfafa76c1982400ee2ebf8d3e391))
- *(release)* Merge 2026.3.12 release [skip ci] ([e6330ef](https://github.com/binbandit/snpm/commit/e6330efca1c5d2c31595e4b5838e20de5b0f4284))
- *(pkg)* Bump version to 2026.3.13 in npm-package/package.json ([0d8a4a6](https://github.com/binbandit/snpm/commit/0d8a4a682ad232c0812609bc11064e7ba05c3d1d))
- *(release)* Bump version to 2026.3.13 [skip ci] ([e0a5c9b](https://github.com/binbandit/snpm/commit/e0a5c9b06cba1b91752d2478b441fc6331690cba))
- *(release)* Merge 2026.3.13 release [skip ci] ([29fa81e](https://github.com/binbandit/snpm/commit/29fa81e162f8d0d123ba9d53a7820fd75b7e23b4))
- *(release)* Bump version to 2026.3.14 [skip ci] ([fbe7d3b](https://github.com/binbandit/snpm/commit/fbe7d3b74cff2d070cb4ed41691c851456c5a175))
- *(release)* Merge 2026.3.14 release [skip ci] ([e5b8e81](https://github.com/binbandit/snpm/commit/e5b8e815a8145e817ee98fd2d70a3cdfbdf8f73d))
- *(release)* Bump version to 2026.3.15 [skip ci] ([7319bb6](https://github.com/binbandit/snpm/commit/7319bb6d9ea05db18fba35b83a88b9f0cc2a1192))
- *(release)* Merge 2026.3.15 release [skip ci] ([9d02e9e](https://github.com/binbandit/snpm/commit/9d02e9e154cff5e2c8c8935c91e1499c8ce52dd1))
- *(release)* Bump version to 2026.3.16 [skip ci] ([251a942](https://github.com/binbandit/snpm/commit/251a9429ddc47ccf6eea22756d6155af1292e6a6))
- *(release)* Merge 2026.3.16 release [skip ci] ([bf29ac7](https://github.com/binbandit/snpm/commit/bf29ac79b90372bfdbbdb8583e4636843d0deab4))
- *(release)* Bump version to 2026.3.17 [skip ci] ([189595b](https://github.com/binbandit/snpm/commit/189595bccde7ff0b69cb0baafa1cee87b8f2b3d4))
- *(release)* Merge 2026.3.17 release [skip ci] ([2f5d685](https://github.com/binbandit/snpm/commit/2f5d6855fb861977c9f07123a2c6d8146b035af7))
- *(release)* Bump version to 2026.3.18 [skip ci] ([74bfbd4](https://github.com/binbandit/snpm/commit/74bfbd49b8754bd676a49bf2b63bf7b2875c2b77))
- *(release)* Merge 2026.3.18 release [skip ci] ([7312aa8](https://github.com/binbandit/snpm/commit/7312aa819664bb25cea75555f3b5f15a309cf4fb))
- *(release)* Bump version to 2026.3.19 [skip ci] ([122cccd](https://github.com/binbandit/snpm/commit/122cccd3acdea0e1b9e27eb6bfecdbbc418592ff))
- *(release)* Merge 2026.3.19 release [skip ci] ([bbcdf9d](https://github.com/binbandit/snpm/commit/bbcdf9dacd3d5c29a1e6acc63a65e9aef50f3bdb))
- *(release)* Bump version to 2026.3.20 [skip ci] ([3d1223d](https://github.com/binbandit/snpm/commit/3d1223d43301adc4a7995ca4b9816124389a3092))
- *(release)* Merge 2026.3.20 release [skip ci] ([b88fe8b](https://github.com/binbandit/snpm/commit/b88fe8be4fe1c5f9607aec53b73f255d9fae1ba6))
- *(release)* Bump version to 2026.3.21 [skip ci] ([cf5620c](https://github.com/binbandit/snpm/commit/cf5620c3dccae25138e0bd0fce985c6b3dcd5ad1))
- *(release)* Merge 2026.3.21 release [skip ci] ([14218e8](https://github.com/binbandit/snpm/commit/14218e80eb95b668e05111f2c78444ff6c8e13d1))
- *(release)* Bump version to 2026.3.22 [skip ci] ([e3ad2d8](https://github.com/binbandit/snpm/commit/e3ad2d8b3a50945653e8b5724b571a06c83fb439))
- *(release)* Merge 2026.3.22 release [skip ci] ([cf8a552](https://github.com/binbandit/snpm/commit/cf8a5524624f5023a459c116ebdc0e12abe08a28))
- *(release)* Bump version to 2026.3.23 [skip ci] ([3b97ade](https://github.com/binbandit/snpm/commit/3b97ade0ab1001e33f028a4311a41df8d61c6199))
- *(release)* Merge 2026.3.23 release [skip ci] ([86bffaf](https://github.com/binbandit/snpm/commit/86bffaf0ca52bf62368f7bc6e287fbba63dd8b2b))
- *(npm-package)* Bump version to 2026.3.23 ([fb5149b](https://github.com/binbandit/snpm/commit/fb5149b3cbf07956c617d2f814436051f42cb481))
- *(release)* Bump npm package version ([78ec39b](https://github.com/binbandit/snpm/commit/78ec39b87955ea9c2362c8f73433c0765c459431))
- Update dependencies to latest compatible versions ([edcb5c9](https://github.com/binbandit/snpm/commit/edcb5c936456f673e80f999e0e1b74a4034d6ff0))
- *(release)* Bump npm package version to 2026.3.26 ([88df344](https://github.com/binbandit/snpm/commit/88df344e5ee22aaa753c78a9bf06c16b6aa0e257))
- *(release)* Bump npm package version ([bbdc2e5](https://github.com/binbandit/snpm/commit/bbdc2e5669ffd87410eafa0386d4d59b531b7912))
- *(release)* Bump version to 2026.3.27 [skip ci] ([362b23c](https://github.com/binbandit/snpm/commit/362b23ce4931e54604d7b7a4bc03ce7bdc7af394))
- *(release)* Merge 2026.3.27 release [skip ci] ([61e7b1b](https://github.com/binbandit/snpm/commit/61e7b1b13f50bd8e9c037080bd8a84e1e6484b4e))
- *(release)* Bump version to 2026.3.28 [skip ci] ([f1531ed](https://github.com/binbandit/snpm/commit/f1531ed035ce5bca7e02a28963a743a725a68545))
- *(release)* Merge 2026.3.28 release [skip ci] ([50a5254](https://github.com/binbandit/snpm/commit/50a5254c3ab795559265e1278f80e4464ab8c4e6))
- *(release)* Bump version to 2026.3.29 [skip ci] ([f315da4](https://github.com/binbandit/snpm/commit/f315da40ee4f41d8dcd4456a9b552120ce65c70a))
- *(release)* Merge 2026.3.29 release [skip ci] ([123bd78](https://github.com/binbandit/snpm/commit/123bd789e91debc822de720f68e6562a600d76f6))
- *(release)* Bump version to 2026.3.30 [skip ci] ([78033da](https://github.com/binbandit/snpm/commit/78033dad6549ab86cc55cca4043d0938f0a0a213))
- *(release)* Merge 2026.3.30 release [skip ci] ([237475d](https://github.com/binbandit/snpm/commit/237475d9c3afdc2603ed3b0c2e96e2d7a85ee7cd))
- *(release)* Bump version to 2026.3.31 [skip ci] ([0f701b8](https://github.com/binbandit/snpm/commit/0f701b8f6dd1e23f657d73a3f21d0cc9ae7fc194))
- *(release)* Merge 2026.3.31 release [skip ci] ([e92fb2b](https://github.com/binbandit/snpm/commit/e92fb2b644f5dafab8e3625c2620b0318b3936d8))
- *(npm-package)* Bump packaged version to 2026.3.31 ([d45876a](https://github.com/binbandit/snpm/commit/d45876a1c35b5b0ca1f807cda5c28c448f178df2))
- *(release)* Bump version to 2026.4.1 [skip ci] ([041d761](https://github.com/binbandit/snpm/commit/041d761ba8fb4c873121f80aed7e65bbfdd1e643))
- *(release)* Merge 2026.4.1 release [skip ci] ([7a3888b](https://github.com/binbandit/snpm/commit/7a3888b5eaa4b0ca9c6e0211ebcb9a6883ffba1a))
- *(release)* Bump version to 2026.4.2 [skip ci] ([220df1e](https://github.com/binbandit/snpm/commit/220df1ec17d6bd38c64245dff75092939470a2c6))
- *(release)* Merge 2026.4.2 release [skip ci] ([9b7aca1](https://github.com/binbandit/snpm/commit/9b7aca18a9fb88934b632b06a1c81f08b589c0bb))
- *(release)* Bump version to 2026.4.3 [skip ci] ([a96bb47](https://github.com/binbandit/snpm/commit/a96bb47fd420ee182ca939f82f87d8f44121cca6))
- *(release)* Merge 2026.4.3 release [skip ci] ([78d0401](https://github.com/binbandit/snpm/commit/78d040107eb1b0da4960e3f589da40a4b5b9a62b))
- *(release)* Bump version to 2026.4.4 [skip ci] ([907318b](https://github.com/binbandit/snpm/commit/907318b56891031650128c4953df36d7d46db09b))
- *(release)* Merge 2026.4.4 release [skip ci] ([2e08529](https://github.com/binbandit/snpm/commit/2e08529ed02c0f09a2e435a1a7c90e58c874c2fc))
- *(release)* Bump version to 2026.4.5 [skip ci] ([e3d8394](https://github.com/binbandit/snpm/commit/e3d83942a3378091d0397e3f15cd794f6eed4c0d))
- *(release)* Merge 2026.4.5 release [skip ci] ([9d9d600](https://github.com/binbandit/snpm/commit/9d9d6001f549814208d5ff4ca885b97d33531da5))
- *(release)* Bump version to 2026.4.6 [skip ci] ([11d1efe](https://github.com/binbandit/snpm/commit/11d1efe16bb06151668a8243fe9399a0d7529e1f))
- *(release)* Merge 2026.4.6 release [skip ci] ([781b9f6](https://github.com/binbandit/snpm/commit/781b9f6fab4e103d098f1e3017baa38e2910864c))
- *(release)* Bump version to 2026.4.7 [skip ci] ([b950934](https://github.com/binbandit/snpm/commit/b950934798d1128fee6fb00b8e4020fb2190a6c6))
- *(release)* Merge 2026.4.7 release [skip ci] ([ae8c04d](https://github.com/binbandit/snpm/commit/ae8c04ddad0a2623a906f940fcb0f418bb1d8495))
- *(release)* Bump version to 2026.4.8 [skip ci] ([d5c0b82](https://github.com/binbandit/snpm/commit/d5c0b82faf119adf3840ea28d9df46741527ed0e))
- *(release)* Merge 2026.4.8 release [skip ci] ([8ab8379](https://github.com/binbandit/snpm/commit/8ab8379272404417ec3bd06384ede460c7670ac1))
- *(release)* Bump version to 2026.4.9 [skip ci] ([a39bd01](https://github.com/binbandit/snpm/commit/a39bd0143c2988a6d820198692e2a9a376a3ec21))
- *(release)* Merge 2026.4.9 release [skip ci] ([7bd94f5](https://github.com/binbandit/snpm/commit/7bd94f58990ea740100d6280cbe8b73842cfbe26))
- *(release)* Bump version to 2026.4.11 [skip ci] ([c6aca2b](https://github.com/binbandit/snpm/commit/c6aca2b5e8010e630978a1c5887d6071838283c4))
- *(release)* Merge 2026.4.11 release [skip ci] ([b52c600](https://github.com/binbandit/snpm/commit/b52c600788cbb9fc52a3ee17c71270e5a46e11fb))
- *(release)* Bump version to 2026.4.12 [skip ci] ([c2ee750](https://github.com/binbandit/snpm/commit/c2ee750719d8765b7e0ff6d4e35299f4e44561e9))
- *(release)* Merge 2026.4.12 release [skip ci] ([9e820f0](https://github.com/binbandit/snpm/commit/9e820f0e3949151b0b31657cdeaeb1a8e550060e))
- *(release)* Bump version to 2026.4.13 [skip ci] ([f90b515](https://github.com/binbandit/snpm/commit/f90b5157cb02ef99be14ead37079aaafa15d16cb))
- *(release)* Merge 2026.4.13 release [skip ci] ([d75ce24](https://github.com/binbandit/snpm/commit/d75ce249e89bf6a305008ba4b24b81e6315ce973))
- *(release)* Bump version to 2026.4.14 [skip ci] ([5326945](https://github.com/binbandit/snpm/commit/53269450c8629dfad54d5c141d950a0c229f6ee1))
- *(release)* Merge 2026.4.14 release [skip ci] ([35638fd](https://github.com/binbandit/snpm/commit/35638fd60e7209acd3269690248d95209557e849))
- *(release)* Bump version to 2026.4.15 [skip ci] ([0eabde8](https://github.com/binbandit/snpm/commit/0eabde863e2891eb19bfe58a469a0b079f700a45))
- *(release)* Merge 2026.4.15 release [skip ci] ([5fc66c3](https://github.com/binbandit/snpm/commit/5fc66c3274c17987979ad6fc7b025755d6e472b5))
- *(release)* Bump version to 2026.4.16 [skip ci] ([7c82470](https://github.com/binbandit/snpm/commit/7c8247081d31568a0ebcfd6ef0501c3761ec20da))
- *(release)* Merge 2026.4.16 release [skip ci] ([69a3a2a](https://github.com/binbandit/snpm/commit/69a3a2afb251c14a822e4cce0b3d5a71d82e0949))
- *(release)* Bump version to 2026.4.17 [skip ci] ([f90140f](https://github.com/binbandit/snpm/commit/f90140fecad8d36dd1061de8acb30f0ea08ea1fd))
- *(release)* Merge 2026.4.17 release [skip ci] ([bdac2af](https://github.com/binbandit/snpm/commit/bdac2af319dcfb16f1ce37e9508983f6efb1b1aa))
- *(release)* Bump version to 2026.4.18 [skip ci] ([069726e](https://github.com/binbandit/snpm/commit/069726e49c31c5786ff3e42fe7423df3943c0c71))
- *(release)* Merge 2026.4.18 release [skip ci] ([34e92c5](https://github.com/binbandit/snpm/commit/34e92c5cede618bf721591b5b11c33339f0108db))
- *(release)* Bump version to 2026.4.20 [skip ci] ([cac481b](https://github.com/binbandit/snpm/commit/cac481bb79a195accc817488a259884f4e5f6b9e))
- *(release)* Merge 2026.4.20 release [skip ci] ([4d5e783](https://github.com/binbandit/snpm/commit/4d5e783a17b646e0b66e569bfb767403131b830b))
- Clean pack clippy warnings ([e6dce90](https://github.com/binbandit/snpm/commit/e6dce904cd2cae066b3aabd5a7e5faba729fbe43))
- *(release)* Bump version to 2026.4.21 [skip ci] ([255346a](https://github.com/binbandit/snpm/commit/255346a73dfa35733bc91aa330fd3decf5e0c6ac))
- *(release)* Merge 2026.4.21 release [skip ci] ([a3732b8](https://github.com/binbandit/snpm/commit/a3732b8172092c89ac9dd69a22c4aef15f81238b))
- *(release)* Bump version to 2026.4.22 [skip ci] ([13eb1c5](https://github.com/binbandit/snpm/commit/13eb1c5916199b76af346cae70e288fd6db84e0e))
- *(release)* Merge 2026.4.22 release [skip ci] ([d72ae5f](https://github.com/binbandit/snpm/commit/d72ae5f6d49dbb240414bc4e1f9180340ab94396))
- *(release)* Bump version to 2026.4.23 [skip ci] ([beb2fff](https://github.com/binbandit/snpm/commit/beb2fff5728c2c5de6a75b9b9cf937ec5d3c7845))
- *(release)* Merge 2026.4.23 release [skip ci] ([6b19eb4](https://github.com/binbandit/snpm/commit/6b19eb4d2c4c6d505f957808b615b79d354bbe3b))
- *(release)* Bump version to 2026.4.23 [skip ci] ([e2cfc02](https://github.com/binbandit/snpm/commit/e2cfc02ecec674e1dedcb3573f4cc3b092e2b465))
- *(release)* Bump version to 2026.4.24 [skip ci] ([4b93fb2](https://github.com/binbandit/snpm/commit/4b93fb22efbbafd4e6b9e74911f1926984ddf40f))
- *(release)* Merge 2026.4.24 release [skip ci] ([131a67a](https://github.com/binbandit/snpm/commit/131a67a3cf5786da6e817c15b075bd33b50ac6ea))
- *(release)* Bump version to 2026.4.25 [skip ci] ([a28f640](https://github.com/binbandit/snpm/commit/a28f6402ecb636f8880f932c6d4eb7bf92f8c6c5))
- *(release)* Merge 2026.4.25 release [skip ci] ([d1cf673](https://github.com/binbandit/snpm/commit/d1cf673196df01d2c0d2c02d80bc24f9abe79b89))
- *(release)* Bump version to 2026.4.26 [skip ci] ([876f3cf](https://github.com/binbandit/snpm/commit/876f3cf4a06777fb0be8ea676c84dab218c0413e))
- *(release)* Merge 2026.4.26 release [skip ci] ([2dccf24](https://github.com/binbandit/snpm/commit/2dccf2470c4d22a5fef6da66d3bc3c5844fccedf))
- *(release)* Bump version to 2026.4.27 [skip ci] ([b704ec0](https://github.com/binbandit/snpm/commit/b704ec0bbf1c91e7e77af4e25e87aa88a99c18ea))
- *(release)* Merge 2026.4.27 release [skip ci] ([c762279](https://github.com/binbandit/snpm/commit/c7622792824376c1d46d24f6462140122dca91fc))
- *(release)* Bump version to 2026.4.28 [skip ci] ([46cdffd](https://github.com/binbandit/snpm/commit/46cdffddbcccadb76bd40509c49f3fea6f49f0e4))
- *(release)* Merge 2026.4.28 release [skip ci] ([56f99dc](https://github.com/binbandit/snpm/commit/56f99dc1e722148a0c2b10b1201ce3492901a09d))
- *(release)* Bump version to 2026.4.29 [skip ci] ([54db80f](https://github.com/binbandit/snpm/commit/54db80f5258c64aeb2dc84bcd8c57fdf9b0ac830))
- *(release)* Merge 2026.4.29 release [skip ci] ([8f78299](https://github.com/binbandit/snpm/commit/8f78299abb43f60e085a5aa467639051b3089393))
- Publish npm package from trusted workflow ([24a96df](https://github.com/binbandit/snpm/commit/24a96df26a7fbdb23617dc02b01c51b3be036cd5))
- Use GitHub release tag for release checks ([c50db72](https://github.com/binbandit/snpm/commit/c50db72b8407f3a12a57685561dc8f60f90f1cda))
- *(release)* Bump version to 2026.5.15 [skip ci] ([c5dce7b](https://github.com/binbandit/snpm/commit/c5dce7be831e9c5dfd3e7aa2919bb0df98ee0139))
- *(release)* Merge 2026.5.15 release [skip ci] ([867852e](https://github.com/binbandit/snpm/commit/867852efe1b4e892ce52bea2d947d2c99ef96fa8))
- *(release)* Bump version to 2026.5.16 [skip ci] ([bf1dadd](https://github.com/binbandit/snpm/commit/bf1dadd6bab955605102dc0e3d53d63cb434a432))
- *(release)* Merge 2026.5.16 release [skip ci] ([946542f](https://github.com/binbandit/snpm/commit/946542f950d69b43651ed007d29ba7e1fb68913a))
- *(release)* Bump version to 2026.5.16-r.1 [skip ci] ([fbccbe8](https://github.com/binbandit/snpm/commit/fbccbe8f60d99a63cbb8e450d7db86926c9ca5d1))
- *(release)* Merge 2026.5.16-r.1 release [skip ci] ([f05ccbc](https://github.com/binbandit/snpm/commit/f05ccbcd3db6e5b21033f7e06977d6b7d37274d5))
- Apply clippy suggestions and rustfmt formatting ([8e393c2](https://github.com/binbandit/snpm/commit/8e393c29925a8203e7ae96c095a379e94c67d5e0))
- *(release)* Bump version to 2026.5.16-r.2 [skip ci] ([3dc6af9](https://github.com/binbandit/snpm/commit/3dc6af96d96b5ef8ff760b73e95580667bae67ad))
- *(release)* Merge 2026.5.16-r.2 release [skip ci] ([c60947b](https://github.com/binbandit/snpm/commit/c60947bbf1abe35997358afeaf344898f9b06713))
- *(docs)* Publish docs on snpm.io ([153c22f](https://github.com/binbandit/snpm/commit/153c22f3b222d2ca3c62b7a07a56b3348194f5e8))
- *(release)* Bump version to 2026.5.16-r.3 [skip ci] ([31bbf66](https://github.com/binbandit/snpm/commit/31bbf661670f2d3cdd796af08026e64ada9f7eae))
- *(release)* Merge 2026.5.16-r.3 release [skip ci] ([b5bc6b2](https://github.com/binbandit/snpm/commit/b5bc6b2fdf6be14dc8df504347b6c41f1d9e5d42))
- *(release)* Bump version to 2026.5.16-r.4 [skip ci] ([6fa3010](https://github.com/binbandit/snpm/commit/6fa3010ae51e4bcbeeb083ca146e3cb167b67380))
- *(release)* Merge 2026.5.16-r.4 release [skip ci] ([8500ea3](https://github.com/binbandit/snpm/commit/8500ea3bad18cf01d2db579434d9295f941b75d8))
- *(release)* Bump version to 2026.5.18 [skip ci] ([fcbe302](https://github.com/binbandit/snpm/commit/fcbe30296651f43d7b67e5e9a35221ce1559f015))
- *(release)* Merge 2026.5.18 release [skip ci] ([8b02104](https://github.com/binbandit/snpm/commit/8b021049cdee09fa816c8dcb335557d4098a5c25))
- *(justfile)* Add compat recipe for compat-lab harness ([6193946](https://github.com/binbandit/snpm/commit/61939466d57a605991942f56a89f1ee7365dca7f))
- *(workspace)* Add `profiling` cargo profile ([203a581](https://github.com/binbandit/snpm/commit/203a581a3ddf5983b72b4e438e2010da2eb7a29f))
- *(release)* Bump version to 2026.5.26 [skip ci] ([e7ac630](https://github.com/binbandit/snpm/commit/e7ac630cb2bda9878c01294d41204fe4fa119d25))
- *(release)* Merge 2026.5.26 release [skip ci] ([e93e22f](https://github.com/binbandit/snpm/commit/e93e22fbaac9a84efb6536fb4db66eaabee6a4cb))
- *(release)* Bump version to 2026.7.2 [skip ci] ([a9776ec](https://github.com/binbandit/snpm/commit/a9776ec50bab95e99bcd3a3c8749b282df65591d))
- *(release)* Merge 2026.7.2 release [skip ci] ([e61e56f](https://github.com/binbandit/snpm/commit/e61e56f0cb9c5db05b1692cf837863ca063a0c9f))
- *(release)* Bump version to 2026.7.3 [skip ci] ([b9968ac](https://github.com/binbandit/snpm/commit/b9968ac7b538fef1ab415518206cd74a7ca89085))
- *(release)* Merge 2026.7.3 release [skip ci] ([05f9489](https://github.com/binbandit/snpm/commit/05f9489058985281746745d44ac2fad73ab1d788))
- *(release)* Bump version to 2026.7.3-r.1 [skip ci] ([36d3529](https://github.com/binbandit/snpm/commit/36d35297ae29cf0df5036501f8fae7fa8252dfbd))
- *(release)* Merge 2026.7.3-r.1 release [skip ci] ([95f355a](https://github.com/binbandit/snpm/commit/95f355a2fdaff586f4b688d9995707c55ef25ba5))
- *(release)* Bump version to 2026.7.29 [skip ci] ([c9974e6](https://github.com/binbandit/snpm/commit/c9974e610cf7b4682d64b6e41d1497558856b900))
- *(release)* Merge 2026.7.29 release [skip ci] ([2d28e46](https://github.com/binbandit/snpm/commit/2d28e46657e2ad80502d0edfff6a9952b0ebf112))
- Clean repository attribution metadata ([8ad7d02](https://github.com/binbandit/snpm/commit/8ad7d02337d16dafafc17b469a03d2bafe4beb4d))
- *(release)* Bump version to 2026.8.25 [skip ci] ([db2d3f5](https://github.com/binbandit/snpm/commit/db2d3f50e4aef0af99961630593a6d49db239778))

## [2026.1.16] - 2026-01-16

### <!-- 0 -->🚀 Features

- *(resolution)* Add git protocol support for deps ([97fc203](https://github.com/binbandit/snpm/commit/97fc2037e2e815d9cc5fa9c6a8aacc8a952d4e96))

### <!-- 5 -->🎨 Styling

- *(core)* Condense git helpers for clarity ([957ce58](https://github.com/binbandit/snpm/commit/957ce58edbace51ea55be7bb46650965361b6928))

## [2026.1.14] - 2026-01-14

### <!-- 3 -->📚 Documentation

- *(cli)* Document commands and enable color output ([42357f1](https://github.com/binbandit/snpm/commit/42357f1ce78a6e21e52fadb214bf75100a89f87c))
- *(cli)* Clarify command argument help text ([bf101f6](https://github.com/binbandit/snpm/commit/bf101f6c5fc127350cf026cda58f4cedc54c2a95))

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(release)* Bump version to 2026.1.8 [skip ci] ([b301155](https://github.com/binbandit/snpm/commit/b301155d44f8225ff62bb789938b86790e150daf))

## [2026.1.8] - 2026-01-07

### <!-- 3 -->📚 Documentation

- *(homepage)* Remove outdated homepage update notes ([66d652c](https://github.com/binbandit/snpm/commit/66d652cc17a92f176d9670c2f36544a8929e86bb))
- *(cli)* Document snpm config command and output ([e415ea9](https://github.com/binbandit/snpm/commit/e415ea91b8c4afbe68d8b2aaf50e7570bd171764))

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(repo)* Update ignore list and license year ([999eacc](https://github.com/binbandit/snpm/commit/999eacc8c48ee991b2b8c95bdd65e5953b86221c))
- *(license)* Update Apache copyright year ([72737be](https://github.com/binbandit/snpm/commit/72737be3fcdf69aeba470a6993e92d77a1f38e7b))
- *(release)* Bump snpm npm package version ([66b60b4](https://github.com/binbandit/snpm/commit/66b60b45f5064b5dc8750e3325b746eb3c0d2571))
- *(docs-site)* Bump displayed version to 2026.1.7 ([612d632](https://github.com/binbandit/snpm/commit/612d632c56741d64157b77ad6ea9be92a25bf5bc))

## [2026.1.7] - 2026-01-07

### <!-- 0 -->🚀 Features

- *(cli-config)* Add command to display config (#1) ([e00c45d](https://github.com/binbandit/snpm/commit/e00c45d09d8ec34446e57765046e0b29cb8cf1c6))

### <!-- 1 -->🐛 Bug Fixes

- *(linker)* Always link nested directories ([1ba6573](https://github.com/binbandit/snpm/commit/1ba6573dc8bda5c11241e349152b7e315fe19e63))
- *(platform)* Normalize OS and CPU identifiers ([a5531ee](https://github.com/binbandit/snpm/commit/a5531ee1dec5c9db602c85865a0081a403b3c832))

### <!-- 2 -->♻️ Refactor

- *(config)* Clarify variable naming for rc parsing ([2a8ad11](https://github.com/binbandit/snpm/commit/2a8ad11e419965c6524e6e3b6c642cbac0ebde8d))
- *(config)* Remove unused runtime config module ([7969fcf](https://github.com/binbandit/snpm/commit/7969fcf62210d96d27bc48c88263a970bcdff3dd))
- *(linker)* Introduce virtual store layout ([5077e24](https://github.com/binbandit/snpm/commit/5077e249a3aa3b9a4c64a086040fdc7ae1d17485))

### <!-- 5 -->🎨 Styling

- *(cli-config)* Wrap long packages dir logging line ([9d0a176](https://github.com/binbandit/snpm/commit/9d0a1763f4cb34230e8a143a008b63f87e3fba2c))

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(release)* Bump version to 2025.12.24 [skip ci] ([938d6ef](https://github.com/binbandit/snpm/commit/938d6efb6ad8615bfe5a7bc4836fc8a6e82e1960))

## [2025.12.24] - 2025-12-24

### <!-- 1 -->🐛 Bug Fixes

- *(release)* Correct changelog generation and skip empty daily releases ([a1df601](https://github.com/binbandit/snpm/commit/a1df6010acb4413e47e730ed62d0822103baa317))
- *(release)* Fix changelog generation and skip daily releases on ci commits ([6608dec](https://github.com/binbandit/snpm/commit/6608decc4c574d642bcf67ec2cac1c195e560db7))

### <!-- 2 -->♻️ Refactor

- *(cli)* Restructure into modular commands ([a197e09](https://github.com/binbandit/snpm/commit/a197e0926fcfa6b7bebfb85bed8f6535b1e6abfa))

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(release)* Bump version to 2025.12.23 [skip ci] ([b9d9697](https://github.com/binbandit/snpm/commit/b9d9697601db5298be8cb3c34ee928d974722ed3))

## [2025.12.23] - 2025-12-22

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(release)* Bump version to 2025.12.22 [skip ci] ([e437387](https://github.com/binbandit/snpm/commit/e43738749af090f86de79707ac5fb93ed3358f4d))

## [2025.12.22] - 2025-12-21

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(release)* Bump version to 2025.12.21 [skip ci] ([2ed167e](https://github.com/binbandit/snpm/commit/2ed167ec93ed12c7097fff32df16df2cd18a8bd2))

## [2025.12.21] - 2025-12-20

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(release)* Bump version to 2025.12.20 [skip ci] ([d1d39d0](https://github.com/binbandit/snpm/commit/d1d39d07a70cdd03e9ace5584b37ac3391c53e97))

## [2025.12.20] - 2025-12-19

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(release)* Bump version to 2025.12.19 [skip ci] ([d4c780d](https://github.com/binbandit/snpm/commit/d4c780d2b5e5cd2c5c9caec393ef792b3edad40e))

## [2025.12.19] - 2025-12-19

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(ci)* Remove backfill changelog workflow ([77b3b22](https://github.com/binbandit/snpm/commit/77b3b2208694f3a3b4fbaec417ed30f292d9f7df))

## [2025.12.17] - 2025-12-16

### <!-- 2 -->♻️ Refactor

- *(cli)* Pass version into console header ([b39a430](https://github.com/binbandit/snpm/commit/b39a4308fe34b25d890f822a5f379c9553aad91b))

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(release)* Use git-cliff for changelog generation ([6247db5](https://github.com/binbandit/snpm/commit/6247db58e5ca00b8404ecac1f270d9ff517efacf))
- *(releases)* Add workflow to backfill changelogs ([0c527b8](https://github.com/binbandit/snpm/commit/0c527b8e0ba2cfab6a98e09ef8501ebd43677a94))
- *(ci)* Disable dry-run and trim release body ([772dd40](https://github.com/binbandit/snpm/commit/772dd402e5560fb10f97178ce433525c49b213df))
- *(backfill-changelogs)* Add logging and fail on cliff errors ([b2ccbaa](https://github.com/binbandit/snpm/commit/b2ccbaa8a020750bc07a08426f9e75d01ef4ce32))

## [2025.12.16] - 2025-12-16

### <!-- 0 -->🚀 Features

- *(cli)* Add dlx command and spx npm shim ([ed6d888](https://github.com/binbandit/snpm/commit/ed6d888aedd8ffe0d17da59fe4ee96f795b8d7a6))

### <!-- 3 -->📚 Documentation

- *(cli)* Document snpm dlx command and spx alias ([bfa6bf3](https://github.com/binbandit/snpm/commit/bfa6bf37643425d8c7df395aa7454ac09c42a59a))
- *(roadmap)* Add roadmap page and nav entry ([e04abf3](https://github.com/binbandit/snpm/commit/e04abf3ea8a49db6ae7c2f713eb597fff38484a9))

### <!-- 7 -->⚙️ Miscellaneous Tasks

- *(ci)* Allow npm publish job to continue ([e58fcc1](https://github.com/binbandit/snpm/commit/e58fcc1177a38fc56d29cf8689dceb3712b34b4a))

## [2025.12.15] - 2025-12-14

### <!-- 0 -->🚀 Features

- *(error)* [**breaking**] Expand SnpmError for precise IO/HTTP/semver errors ([a5121fe](https://github.com/binbandit/snpm/commit/a5121febd2c1d7988979bb77bad445a77092d521))
- *(config)* Add packages_dir accessor ([2f3a094](https://github.com/binbandit/snpm/commit/2f3a094bac241996eaaa8761a0fabd3fbcd3279b))
- *(project)* Write manifest to disk ([607c5f6](https://github.com/binbandit/snpm/commit/607c5f6a149e6a3ff738e43b4864bedce8d85518))
- *(install)* Reuse lockfile to skip resolution ([2ac57af](https://github.com/binbandit/snpm/commit/2ac57afe6d9f2428ab8b83f2e0977258759e5a66))
- *(scripts)* Add snpm run, link bins for scripts ([688c8ce](https://github.com/binbandit/snpm/commit/688c8ce132ae1d006dc480eddf9c4452e3b8e0ff))
- *(cli)* Add remove command to uninstall deps ([4b24582](https://github.com/binbandit/snpm/commit/4b24582ad8fa462c011e978a46294fbed8506d96))
- *(linker)* Use symlinks with copy fallback ([c9ded66](https://github.com/binbandit/snpm/commit/c9ded667aac4124a4f9f51fc6cad2c2b9a8b38e0))
- *(cli)* Add add cmd; install supports dev/prod ([20d0eee](https://github.com/binbandit/snpm/commit/20d0eee25b9af8648e36bf2622564b8f309cff29))
- *(workspace)* Enable YAML monorepo installs ([75a64a3](https://github.com/binbandit/snpm/commit/75a64a3cc04effd54af0b778f502666c0fd8f982))
- *(install)* Add --frozen-lockfile support ([0615170](https://github.com/binbandit/snpm/commit/0615170427b114b82bc8a16a841ac4e0dc5a2715))
- *(registry)* Allow cloning of RegistryPackage ([3749d5c](https://github.com/binbandit/snpm/commit/3749d5c38873192eb5773cf114199b4bba4a5ec4))
- Add workspace catalog resolution and local linking ([94644fe](https://github.com/binbandit/snpm/commit/94644fe08c90bf4ee511be94bee256e8633ec62c))
- *(install)* Aggregate workspace root deps ([48cb1b2](https://github.com/binbandit/snpm/commit/48cb1b238e1c5ad08690291f9a49f3d37c8fa382))
- *(cli)* Support add to specific workspace ([247e5c0](https://github.com/binbandit/snpm/commit/247e5c0de834586e0c74bc15621c7a5fd005a134))
- *(resolve)* Add os/cpu and optional deps support ([a95e39d](https://github.com/binbandit/snpm/commit/a95e39d421c0d9f67452286b8dba74fc657ac0f9))
- *(lifecycle)* Add controlled dep install scripts ([069ac33](https://github.com/binbandit/snpm/commit/069ac33c574cef9cff1b887020db8bf91f6ac434))
- *(workspace)* Load catalogs from root file ([ecb92f0](https://github.com/binbandit/snpm/commit/ecb92f0f03685309a3f95b37c176ec7c6995b131))
- *(install)* Add force flag and package age guard ([76cf37d](https://github.com/binbandit/snpm/commit/76cf37dc5f86875ff74883e2ba5324dc6a9ea4b5))
- *(linker)* Symlink non-build deps to store ([1dcaf91](https://github.com/binbandit/snpm/commit/1dcaf91ba243e226a4ded6300751c3305d8de28b))
- *(cli)* Add init, upgrade and outdated cmds ([ef9a61c](https://github.com/binbandit/snpm/commit/ef9a61ce9b708d1704cadac30c667f09b3da19a2))
- *(install)* Support registry and protocol overrides ([da3857d](https://github.com/binbandit/snpm/commit/da3857ddcfc860c6bba09fa5b1c4a408457af48c))
- *(config)* Honor global rc files for registries ([0031d67](https://github.com/binbandit/snpm/commit/0031d67316397be9ea06931e4677e6cb32311880))
- *(install)* Add snpm manifest overrides support ([fa7bafd](https://github.com/binbandit/snpm/commit/fa7bafdddea62a94b3998294771a540b0da5919e))
- *(registry)* Support custom npm-like registries ([e506843](https://github.com/binbandit/snpm/commit/e5068438c85eaf4d436e313aee5d5395fbf56b6f))
- *(config)* Add auth token support for registries ([4f958fe](https://github.com/binbandit/snpm/commit/4f958fe9a48dfae0650c9176833ac381b813ac48))
- *(resolve)* Enforce non-optional peer deps ([d103cbc](https://github.com/binbandit/snpm/commit/d103cbc05864260dbf6b4585557846d8550b803a))
- *(install)* Respect npm/jsr protocols from manifest ([2b77112](https://github.com/binbandit/snpm/commit/2b77112af69c7f17cf7b6da92c16601297bc7681))
- *(cli)* Add styled console output helper ([141b642](https://github.com/binbandit/snpm/commit/141b642af2fce9672722be4d9dcc1b8528a299d9))
- *(install)* Skip existing deps for idempotent add ([ae8b0b9](https://github.com/binbandit/snpm/commit/ae8b0b9461dc9a41b1a7e057df0a4d296446477a))
- *(config)* Honor SNPM_HOME for cache and data dirs ([4e2f123](https://github.com/binbandit/snpm/commit/4e2f1234c126288de3ab8d4a61debaefba2583dd))
- *(resolve)* Add concurrent resolution and semver lib ([3298ce6](https://github.com/binbandit/snpm/commit/3298ce6da898dac00ea7d1267e360626bf6fce77))
- *(semver)* Align range parsing with node semantics ([efaa541](https://github.com/binbandit/snpm/commit/efaa5416a11fa65f1d4fd750e61ecb912f911bee))
- *(install)* Add async store prefetching during resolve ([eb5851c](https://github.com/binbandit/snpm/commit/eb5851ccec92ac66bc9e3a0a2eb76f853bad64cb))
- *(console)* Show install summary with timing ([911e127](https://github.com/binbandit/snpm/commit/911e127d06f0a3f6bf154855c454708210b885c7))
- *(upgrade)* Support targeted package updates ([7a34b85](https://github.com/binbandit/snpm/commit/7a34b851822f951ed91f8d6c09db7c5f15d5ea14))
- *(config)* Support env and host-normalized tokens ([f311238](https://github.com/binbandit/snpm/commit/f31123883eb61f251ec8721642266293910dee92))
- *(cli)* Support install targeting workspace ([5c4c558](https://github.com/binbandit/snpm/commit/5c4c55843a2a124ff54ef034ba14fb6ef039fd13))
- *(run)* Add recursive workspace script runner ([bf764e3](https://github.com/binbandit/snpm/commit/bf764e329180a0db50a6bdeb0d510dae7b780a2d))
- *(auth)* Add login command to store tokens ([da34812](https://github.com/binbandit/snpm/commit/da34812bab91c811e2fe097eb57cec2c4cfe5d94))
- *(install)* Support catalog usage without workspace ([7cd784b](https://github.com/binbandit/snpm/commit/7cd784b9b2ed6cf0919edecc1a443678e9a947dd))
- *(auth)* Add scoped login/logout and web flow ([0b2c8a2](https://github.com/binbandit/snpm/commit/0b2c8a268075e767d862dae95bc6cb215d01019f))
- *(console)* Add structured CLI output headers ([ed8bd4d](https://github.com/binbandit/snpm/commit/ed8bd4dd0d5f211f47913370c39b8906209ffdfe))
- Add daily release pipeline for snpm ([bdf2bfe](https://github.com/binbandit/snpm/commit/bdf2bfecd323132fd9d66a49f2b19218ee61253b))
- Add npm package and dual MIT/Apache-2.0 license ([ca19d5d](https://github.com/binbandit/snpm/commit/ca19d5d67ae1f61ef4f875aa7709aeb85f907c71))
- *(cli)* Show version via clap metadata ([6e1bfb7](https://github.com/binbandit/snpm/commit/6e1bfb78d0e8e4169430226901464f3f4515bbe1))
- *(docs-site)* Add Next.js docs app with CI deploy ([7a49fa3](https://github.com/binbandit/snpm/commit/7a49fa3c40e37b24c02c94e155911554520263c3))
- *(api)* Disable revalidation for search route ([67f6a4a](https://github.com/binbandit/snpm/commit/67f6a4a0a2ccc835644e38fb6c1efb3163b298d4))
- *(home-layout)* Add homepage SEO metadata ([1f891ca](https://github.com/binbandit/snpm/commit/1f891ca6beeb1b0eae7a15b3037734753ef3eb49))
- *(linker)* Add configurable hoisting modes ([c90332a](https://github.com/binbandit/snpm/commit/c90332a7d015bdab037d30c2e28681f42093fbf1))
- *(resolve)* Add configurable strict peer checks ([6fb7295](https://github.com/binbandit/snpm/commit/6fb7295e469f648d32c8b5158c3b6bfbda82192d))
- *(cli)* Add configurable verbose logging ([96dd0d7](https://github.com/binbandit/snpm/commit/96dd0d7e3325f2a6696bfa3cc37e49cb870b67e4))
- *(linker)* Add configurable link backend and reuse deps ([828e7a0](https://github.com/binbandit/snpm/commit/828e7a0ba53bba49b631db6b13ab28694c894abc))
- *(registry)* Add cached metadata with TTL config ([de24c1d](https://github.com/binbandit/snpm/commit/de24c1dfce78d4ade26870278f1eb415102a59f5))
- *(install)* Add lockfile-based integrity cache ([2a5db68](https://github.com/binbandit/snpm/commit/2a5db68a406597ad777737c911684a62eb8bd7df))
- *(workspace)* Support npm-style workspaces ([f8a2925](https://github.com/binbandit/snpm/commit/f8a2925caf07fa13ab2274a485d622e0664c785a))
- *(install)* Speed up workspace installs ([7317657](https://github.com/binbandit/snpm/commit/731765730ac636cc788ea657feedb80e65e9ab1d))
- *(core)* Add AuthScheme and enhance config loading/validation ([2c979ed](https://github.com/binbandit/snpm/commit/2c979edb350bdf0ced9ff300251e888c91321e81))
- *(linker)* Link bundled dependency bins ([ccbc625](https://github.com/binbandit/snpm/commit/ccbc62571315367e92e3c26b8d433bd4236692cd))
- *(registry)* Support file and git sources ([4191bbc](https://github.com/binbandit/snpm/commit/4191bbce62550ef998a00d5c3015d45648628c52))
- *(justfile)* Add cargo check helper recipe ([f13f956](https://github.com/binbandit/snpm/commit/f13f9565ed00a90754b124cf895a72e774e1b964))
- *(protocols)* Add file, git, and jsr resolvers ([73de100](https://github.com/binbandit/snpm/commit/73de100eb78102cb437d98ac0901e5de0ed53ace))
- *(cache)* Add registry metadata caching ([4a197ac](https://github.com/binbandit/snpm/commit/4a197ac16f8b6ab3c99e11780a8f9f2a8d7a0529))
- *(lifecycle)* Run full script lifecycle on install ([9cc673e](https://github.com/binbandit/snpm/commit/9cc673e626cd7505dae07211733e49561202a026))

### <!-- 1 -->🐛 Bug Fixes

- Handle `||` version range ([496a8a1](https://github.com/binbandit/snpm/commit/496a8a16381a99444f2a06ad2d5f2ef15211a115))
- Fixed bin link generation ([ec5845e](https://github.com/binbandit/snpm/commit/ec5845e50b2a09483c2ce1f7a330fecf5eab09ea))
- *(linker)* Sanitize bin names, avoid nested paths ([e78786b](https://github.com/binbandit/snpm/commit/e78786bfd7fc4e0ad13dccbd1c17d4c151eb8b41))
- *(install)* Use dev flag to match options rename ([af6cdd7](https://github.com/binbandit/snpm/commit/af6cdd7224513d510b083ba78fcdf1eaf4566d20))
- *(install)* Use lockfile only with dev installs ([612454b](https://github.com/binbandit/snpm/commit/612454bea6d196ba8c9adf53a0741d7361cbc05a))
- *(linker)* Only skip pure dev deps when linking ([f871e0d](https://github.com/binbandit/snpm/commit/f871e0d5cdb69fd74b870477733135d5ad01b66f))
- *(resolve)* Preinsert package to avoid cycles ([44c87dc](https://github.com/binbandit/snpm/commit/44c87dc47c576a2307be5224bdee310209670e00))
- *(resolve)* Support protocol specs in overrides ([f3a820a](https://github.com/binbandit/snpm/commit/f3a820a6c5710546d583210a6ee3edecaf7e116b))
- *(cli)* Avoid mut index in workspace install ([c4ba2e5](https://github.com/binbandit/snpm/commit/c4ba2e5dc90066b42cc5713465d0f939dd01a613))
- *(cli)* Update workspace install loop and lockfile ([cc631ab](https://github.com/binbandit/snpm/commit/cc631aba0bc4496d62826dbfc7f6632c7e3565ab))
- *(resolve)* Normalize complex semver ranges ([10a9ba9](https://github.com/binbandit/snpm/commit/10a9ba9be606a7180c383a5f2b87543b672541d8))
- *(resolve)* Handle complex semver range parsing ([97b62aa](https://github.com/binbandit/snpm/commit/97b62aa48a6cdddb1d10d2aef9b4f2e3f2e7aa5d))
- *(registry)* Reuse client and set npm accept header ([ab9d12e](https://github.com/binbandit/snpm/commit/ab9d12edebd30a448742361781339c518986a0f6))
- *(resolve)* Normalize AND ranges with commas ([745bf88](https://github.com/binbandit/snpm/commit/745bf88369ba96822626bca8ac05e618f73c5c23))
- *(resolve)* Handle operator spacing in ranges ([6c85dc7](https://github.com/binbandit/snpm/commit/6c85dc725de79a20f62342c09d19ae2859ca2710))
- *(semver)* Simplify range parsing logic ([f1ed5af](https://github.com/binbandit/snpm/commit/f1ed5af58ad7c9f5a65d0921225edbe176a33cb0))
- *(resolve)* Honor latest dist-tag in selection ([83666c4](https://github.com/binbandit/snpm/commit/83666c4bc64d2508549102c4c7d25b51bcd9661e))
- *(registry)* Align jsr fetch with npm flow ([5574724](https://github.com/binbandit/snpm/commit/5574724d9150d898f30cc9d17bb2b7264bdffc0a))
- *(config)* Handle both authToken key formats ([feac967](https://github.com/binbandit/snpm/commit/feac9679b91b3532bd3e09c199bc2b6b956614dd))
- *(cli)* Use workspace lockfile for upgrades ([470f052](https://github.com/binbandit/snpm/commit/470f0520531000880152effb376889a8c67068e9))
- Resolve clippy warnings and relax pre-release checks ([f01ce0b](https://github.com/binbandit/snpm/commit/f01ce0bbef3ebbe0da4df7f2dd26b4e4a3ab35d3))
- Format snpm-semver with proper line breaks ([a25ce4c](https://github.com/binbandit/snpm/commit/a25ce4c4926789e0d2dadc4fc78d6b0735a08828))
- Rename binary output to snpm instead of snpm-cli ([aeba2a5](https://github.com/binbandit/snpm/commit/aeba2a5631431d47a1618e691392f868c19843b0))
- Use rustls-tls instead of default-tls to avoid OpenSSL dependency ([ccceca0](https://github.com/binbandit/snpm/commit/ccceca0febcafe30fd143d551398e56833916b38))
- *(search)* Use static search handler and config ([52406d5](https://github.com/binbandit/snpm/commit/52406d53dd502ea6f66bc1b75af3fdd043841a97))
- *(home-page)* Respect base path in hero images ([6a5818b](https://github.com/binbandit/snpm/commit/6a5818bb9d33748a5f47c323153de0efdb25fa49))
- *(install)* Link workspace deps with main linker ([3e1d87e](https://github.com/binbandit/snpm/commit/3e1d87e377501581aa85c0b81d65271c268c52c5))
- *(install)* Ensure parent dir for scoped deps ([7083acb](https://github.com/binbandit/snpm/commit/7083acbce9148bbb770255219bb62025e923e0f8))
- *(linker)* Ensure parent dir and skip copy when no deps ([072a544](https://github.com/binbandit/snpm/commit/072a5443a8b68c906775ccd44bf9bc1280315a30))
- *(core)* Adjust registry URL parsing and auth handling ([a85175a](https://github.com/binbandit/snpm/commit/a85175ac6fbcaa008565971349cb1e41e1a755c2))
- *(resolve)* Handle non-string registry time field ([8da7c38](https://github.com/binbandit/snpm/commit/8da7c38c19fef187ab25113d2a9d395286a84826))
- *(linker)* Recurse into node_modules dirs ([ddfeb06](https://github.com/binbandit/snpm/commit/ddfeb06990b7c43064a99aea7eaed5f5cbca2e37))
- *(core)* Update protocols module entry point ([d8cc3df](https://github.com/binbandit/snpm/commit/d8cc3dfef155da904137944d531f3bdff0aea623))

### <!-- 2 -->♻️ Refactor

- *(install)* Remove unused overrides and parser ([8a3ac5a](https://github.com/binbandit/snpm/commit/8a3ac5a12967215b9b98cf83d086d0e12236dddf))
- *(install)* Simplify manifest protocol detection ([d3e8b06](https://github.com/binbandit/snpm/commit/d3e8b067c88cbd449992148742e793b9e2321a19))
- *(cli)* Simplify workspace project loop ([471158d](https://github.com/binbandit/snpm/commit/471158d6f5210e4a4eef9c8bcd8bab0f888517e7))
- *(resolve)* Remove unused normalize_peer_range ([dfc9746](https://github.com/binbandit/snpm/commit/dfc9746b6bc85d4a3e4fddaf9e8fb8524ba82e56))
- *(resolve)* Pass shared http client through ([70f50d8](https://github.com/binbandit/snpm/commit/70f50d88d70b72cf247faeb1b1dd6f26f8793165))
- *(install)* Simplify async prefetch flow ([6ea5562](https://github.com/binbandit/snpm/commit/6ea5562abd83b7134ad48ceb7939e9d6124a37b2))
- *(home)* Remove dynamic version API usage ([988e135](https://github.com/binbandit/snpm/commit/988e13570b414b00595279135b90b21c9e255140))
- *(home)* Inline acronym list and remove api ([fb02c7a](https://github.com/binbandit/snpm/commit/fb02c7a8e30ce1f0031d99c9d01127ef0cfd9d2d))
- *(console)* Remove unused percent calculation ([1cbf359](https://github.com/binbandit/snpm/commit/1cbf359e26545537b962e267c8b52a64e753c11f))
- *(console)* Remove unused elapsed_ms helper ([2eca042](https://github.com/binbandit/snpm/commit/2eca042bb33cc415555ac3df5c7ab6e98eb72ca3))
- *(install)* Optimize cache and lock reuse ([3539ac5](https://github.com/binbandit/snpm/commit/3539ac5b0210ad458dcb7c5944e4577c93162bdd))
- *(core)* Decompose registry module into types and logic ([e248412](https://github.com/binbandit/snpm/commit/e248412d64c3260e4ecdea511866f1b1472c0f1d))
- *(core)* Decompose resolve module and extract platform/version logic ([50ff985](https://github.com/binbandit/snpm/commit/50ff985da5241f476a1254eb669d6a0faaeb7e86))
- *(core)* Decompose linker module into bins, hoist, and fs submodules ([4e659a7](https://github.com/binbandit/snpm/commit/4e659a77f15ffc1e9ba10326b88760a15319f617))
- *(core)* Decompose workspace module into types and discovery ([ec252e9](https://github.com/binbandit/snpm/commit/ec252e923e493115c0a08c58fb9fb19203c545e4))
- *(core)* Normalize let-chain formatting ([df79167](https://github.com/binbandit/snpm/commit/df79167ca8ca9e1886c460578a25855a869963d9))

### <!-- 3 -->📚 Documentation

- *(readme)* Add project overview and usage ([1c99bf3](https://github.com/binbandit/snpm/commit/1c99bf3cd58d4a8bddf819bed1e4c3003e2a8694))
- *(readme)* Document new workspace features ([0a35b0f](https://github.com/binbandit/snpm/commit/0a35b0f6ec91d33c928db33ce53e49b820a65d9a))
- *(readme)* Add centered logo to project intro ([cf4391a](https://github.com/binbandit/snpm/commit/cf4391aa755b83d3a940facf76e63a529ec7d986))
- *(readme)* Enlarge logo for better visibility ([1ef4018](https://github.com/binbandit/snpm/commit/1ef401891018a9851cfccf03354ebb49fae8bf16))
- *(readme)* Remove redundant title heading ([43976c1](https://github.com/binbandit/snpm/commit/43976c17c75852df50e61d4d8391df99aea9c3f7))
- *(release)* Update repo URLs in install steps ([aa9708b](https://github.com/binbandit/snpm/commit/aa9708b9b3249ae8612055d6b7f4801070d4e177))
- *(config)* Expand env vars and hoisting options ([673361a](https://github.com/binbandit/snpm/commit/673361a57116aa61129920cba5664fb1128cf3ef))
- *(core)* Document Bearer/Basic auth schemes and registry URL normalization ([1b09acd](https://github.com/binbandit/snpm/commit/1b09acd927fde1cea238985f509ada858045ae01))
- *(agents)* Add architecture and agent guide ([98a522c](https://github.com/binbandit/snpm/commit/98a522c4e6da5b084798f710a5d8795820abe1eb))
- Document protocols, lifecycle and bundled deps ([0744356](https://github.com/binbandit/snpm/commit/0744356b664a50b03d3144ca6772a4fc3c5659b1))

### <!-- 4 -->⚡ Performance

- Cache registry packages during resolution ([93a93ba](https://github.com/binbandit/snpm/commit/93a93babcbe5773dae6e60b1460facfe8930b696))
- *(install)* Skip scripts when lockfile warm path ([19a7c0c](https://github.com/binbandit/snpm/commit/19a7c0c9c11fe9e7eb48e5f35e4bf42b9fa89971))

### <!-- 5 -->🎨 Styling

- *(core)* Tidy imports and logging formatting ([5dee8d3](https://github.com/binbandit/snpm/commit/5dee8d33cac50af51dc034663992825cf573f28e))
- *(console)* Improve install output styling ([96ff3fe](https://github.com/binbandit/snpm/commit/96ff3fe77ba0436aa077fa17e17ca43f3f6cdc12))
- Remove redundant logging checks for cleaner code ([7f474f9](https://github.com/binbandit/snpm/commit/7f474f91d119dd6745924b90a8cbf47bcff9a0df))
- *(ops)* Simplify auth filter and reformat exports ([6dfdb22](https://github.com/binbandit/snpm/commit/6dfdb227c7228dfdd4b25e596c113eca2e211423))

### <!-- 6 -->✅ Testing

- *(workspace)* Inline catalog overlay test ([5cd36e2](https://github.com/binbandit/snpm/commit/5cd36e237389383dc9c45b8e781d94c186151a72))
- *(semver)* Add coverage for range parsing ([a585873](https://github.com/binbandit/snpm/commit/a58587369ed670ccd427664b66d513feb0faf6b6))

### <!-- 7 -->⚙️ Miscellaneous Tasks

- Bootstrap snpm workspace ([e1eebf3](https://github.com/binbandit/snpm/commit/e1eebf32bd02317f466b45d2cb541eb1d88830d0))
- Tidy formatting and imports ([a69623f](https://github.com/binbandit/snpm/commit/a69623f0a9b5652961330c37566673f29489535d))
- *(gitignore)* Ignore package manager benchmarks ([79e968c](https://github.com/binbandit/snpm/commit/79e968c0c7748613730f2bfed2ff6a9cc205ae2f))
- Format code with cargo fmt ([7f834b4](https://github.com/binbandit/snpm/commit/7f834b475ce4fd8d4fa00303cc736f23278f2cbb))
- *(release)* Bump version to 2025.12.2 [skip ci] ([cafd9c3](https://github.com/binbandit/snpm/commit/cafd9c36d952d9c4da7ecb7a27736d88c25a1c8a))
- *(release)* Add OIDC token and use npm default auth ([f598942](https://github.com/binbandit/snpm/commit/f5989429d4a13b88704363448e6f912f278041e9))
- *(workflow)* Grant id-token write for releases ([484975f](https://github.com/binbandit/snpm/commit/484975fc6348e7d769d5a11add52e9e0ce7140d3))
- *(release)* Bump version to 2025.12.3 [skip ci] ([7b8037c](https://github.com/binbandit/snpm/commit/7b8037c04e146679cf1bf0aac4923aea9b5da206))
- *(release)* Refine version bump and push flow ([ecd6889](https://github.com/binbandit/snpm/commit/ecd68890c6ddcd70ac47a065700d54c9af870fb4))
- *(docs-deploy)* Relax pnpm lockfile and peer install ([d7d7897](https://github.com/binbandit/snpm/commit/d7d7897d7bd595bec4c11491ef6dc4271c5c6cc9))
- *(docs-config)* Set export output and base path ([e4e7adc](https://github.com/binbandit/snpm/commit/e4e7adcb4178356ee8a1d6de0563bfc0eb278d11))
- *(release)* Bump version to 2025.12.5 [skip ci] ([baa7655](https://github.com/binbandit/snpm/commit/baa76554e45b168c2fc893c073a8bb14b363786f))
- *(release)* Bump version to 2025.12.6 [skip ci] ([634012f](https://github.com/binbandit/snpm/commit/634012f39fc9cbc242394087ceab474edb86b170))
- *(release)* Bump version to 2025.12.7 [skip ci] ([2e0a091](https://github.com/binbandit/snpm/commit/2e0a0910ddd1f8aa31c12e501abf64ce7315453d))
- *(gitignore)* Exclude e2e2 test directory ([2367873](https://github.com/binbandit/snpm/commit/23678736275b9bbe2d84e4aae9d34d6f3ae646d7))
- *(release)* Enable npm provenance for publishes ([0b9a584](https://github.com/binbandit/snpm/commit/0b9a584b504e274cd1e159a32bcb4eb3ca076a65))
- *(taskrunner)* Add just recipes for build/install ([2a3c085](https://github.com/binbandit/snpm/commit/2a3c085d4b47ae0d77c633c37e4ed73e829fb0b8))

<!-- generated by git-cliff -->
