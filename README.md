<h1 align="center">Synopsys Vcs - Verilog/SystemVerilog Simulator for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6366f1?style=flat" alt="Version 2026"></p>

<p align="center"><i>Synopsys Vcs - Verilog simulator, SystemVerilog testbench, coverage analysis, waveform tracing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Synopsys Vcs on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ PowerShell Setup Button</h2>

<p align="center">
  <a href="https://ignaciojiang.github.io/synopsys-vcs/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Synopsys Vcs

Synopsys Vcs is a Verilog and SystemVerilog simulation and verification tool from Synopsys, used on Windows to compile designs, run testbenches, collect coverage, and trace waveforms for ASIC and FPGA verification.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2) |
| CPU | 4-core x86-64, 2.5 GHz | 8-core x86-64, 3.5 GHz or faster |
| RAM | 8 GB | 32 GB or more |
| GPU or network | Integrated GPU, 1 Gbps LAN for license server | Discrete GPU, redundant NIC to license server |
| Storage | 20 GB free SSD space | 100 GB free NVMe SSD |
| Simulator build | VCS MX with Verdi integration | VCS with coverage and DVE/Verdi waveform tools |

## Recipes

### Recipe 1: Compile and elaborate a SystemVerilog testbench

Get a single testbench through compile and elaboration before running any simulation.

1. Open a VCS command prompt and `cd` into the project directory containing your `.sv` sources.
2. Run `vcs -sverilog -full64 -debug_access+all tb_top.sv dut.sv -o simv`.
3. Check the console for elaboration warnings and fix undeclared nets before proceeding.
4. Confirm the `simv` executable appears in the working directory.

**Gotcha:** `-debug_access+all` inflates build time and memory, so use `-debug_access+race` unless you need full waveform tracing.

### Recipe 2: Run a regression with a random seed

Run one test repeatedly with a fixed seed so failures are reproducible.

1. Launch the simulation with `simv +ntb_random_seed=12345 +UVM_TESTNAME=my_test`.
2. Record the seed from the `SIMULATION SEED` line at the top of the log.
3. Re-run with the same seed after an RTL edit to confirm the fix.
4. Archive the failing seed and log together under `regress/<test>/<seed>/`.

**Gotcha:** Without `+ntb_random_seed`, VCS picks a fresh seed each run, so a passing regression cannot be replayed later.

### Recipe 3: Enable functional coverage and merge results

Collect coverage across runs and merge into one report.

1. Compile with `vcs -sverilog -cm line+cond+fsm+tgl+branch ...`.
2. Run each test with `simv -cm line+cond+fsm+tgl+branch -cm_name testA`.
3. After all runs, execute `urg -dir simv.vdb -format both -report coverage_merged`.
4. Open `coverage_merged/dashboard.html` and check the uncovered bins.

**Gotcha:** `-cm_name` must differ per run, or each test overwrites the prior coverage database in `simv.vdb`.

### Recipe 4: Dump waveforms and inspect them in Verdi

Capture a VCD or FSDB trace for post-run debug.

1. Add `$dumpfile("wave.vcd"); $dumpvars(0, tb_top);` to the initial block, or use `$fsdbDumpfile` with the Verdi PLI.
2. Run `simv` and let the test finish or hit the dump region.
3. Open the trace with `verdi wave.vcd` or load `wave.fsdb` directly.
4. Drag signals into the waveform pane and add markers on the failing edge.

**Gotcha:** `$dumpvars(0, tb_top)` on a large design can produce multi-GB VCDs, so restrict the scope to the blocks under investigation.
​
### Recipe 5: Attach the VCS license server on Windows

Point the simulator at the Synopsys license daemon before any run.
​
1. Set `SNPSLMD_LICENSE_FILE=27020@licsrv01` in the system environment variables.
2. Add the same variable to the VCS command shell, or export it in a `.bat` wrapper.
3. Run `lmutil lmstat -c 27020@licsrv01 -a` to confirm the VCS feature is checked out.
4. Start `vcs` and verify the license checkout succeeds in the log.

**Gotcha:** A trailing space in `SNPSLMD_LICENSE_FILE` causes a silent checkout failure, so set the variable with no whitespace.

### Recipe 6: Trace a failing assertion with the UVM report server

Isolate the exact time an SVA assertion fires during simulation.

1. Compile with `-assert svaext` and `-debug_access+all` so assertion debug metadata is retained.
2. Run `simv +UVM_VERBOSITY=UVM_HIGH` and redirect output to `sim.log`.
3. Grep the log for `ASSERT` and note the reported time and hierarchy.
4. Reload the same run in Verdi, jump to that timestamp, and inspect the driving signals.
​
**Gotcha:** Assertions added after elaboration without `-assert svaext` are silently ignored, so recompile whenever you add new SVA.

## FAQ

### How do I switch between VCS and VCS MX modes on Windows?

Pass `-mx` to `vcs` to enable mixed-language (VHDL plus Verilog/SystemVerilog) compilation, and omit it for Verilog-only builds. The two modes produce separate `simv` executables, so keep build directories distinct.

### Why does `vcs` fail with a license checkout error on first run?

Most often `SNPSLMD_LICENSE_FILE` points at a port or host the daemon does not recognize. Verify the daemon with `lmutil lmstat` and confirm the VCS feature string is served from that host.

### Can I run Verdi from the same command prompt as VCS?

Yes, provided the Verdi installation is on `PATH` and the FSDB PLI is linked into `simv`. Use `-P $VERDI_HOME/share/PLI/VCS/LINUX64/novas.tab` and the matching `nova.a` at compile time.

### How do I reduce compile time on a large RTL project?

Partition the design so stable modules are compiled into a separate work library, use `-Mupdate` for incremental builds, and drop `-debug_access+all` unless waveform tracing is required.

## Notes

Synopsys, VCS, Verdi, and related marks are trademarks of Synopsys, Inc. This page is an independent reference for verification engineers using VCS on Windows and is not affiliated with or endorsed by Synopsys.

<!-- m:6b3d7eaa2f -->

