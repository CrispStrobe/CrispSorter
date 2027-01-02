# GPU runtime for CrispEmbed

CrispEmbed (OCR, embeddings) runs on ggml. This page explains which ggml
backends the packaged app carries, how it picks a device, and how the
optional NVIDIA CUDA pack works.

## What ships

| Platform | CrispEmbed runtime | GPU |
|---|---|---|
| Windows x64 | `crispembed-windows-x86_64-vulkan.zip` | Vulkan (any vendor); CPU without a Vulkan loader |
| Linux x64 | `crispembed-linux-x86_64.tar.gz` | CPU only, until CrispEmbed publishes `crispembed-linux-x86_64-vulkan.tar.gz` |
| macOS arm64 | `crispembed-macos-arm64.tar.gz` | Metal |

CrispASR's archives carry ggml libraries under the same file names. One copy
is loaded per process, so the staging steps copy CrispEmbed's last, and
`scripts/check_native_runtime_stage.py` fails the release if any staged ggml
library differs from CrispEmbed's or if the Vulkan module is missing.
CrispASR runs on CrispEmbed's ggml: it is built from an older commit of the
same ggml and imports only functions CrispEmbed's build exports.

Before this change, the 0.15.7 Windows package carried a CPU-only
`crispembed.dll` next to CrispASR's Vulkan ggml, so CrispEmbed ran on Vulkan
by accident. The Linux package ran both engines on CPU.

## Device choice

At start (`gpu_runtime::activate_process`, called from `main` for the app,
the CLI and the OCR worker), CrispSorter:

1. loads the CUDA pack if it is installed and the preference allows it;
2. lists the ggml devices;
3. tells CrispEmbed which device to use.

| Preference | Device |
|---|---|
| `auto` (default) | CUDA, else a discrete Vulkan GPU, else CPU. Integrated GPUs share system memory and are rarely faster than the CPU backend. |
| `cuda` | CUDA; falls back to `auto` without a CUDA device. |
| `vulkan` | The discrete Vulkan GPU, else the integrated one. |
| `cpu` | CPU. |

Set it in **Settings → Diagnostics → GPU acceleration**, with
`crispsorter runtime prefer <auto|cuda|vulkan|cpu>`, or for one run with
`CRISPSORTER_GPU_DEVICE`. Changes apply at the next start.

The start-up line in the log and the `gpu_runtime` field of
`crispsorter doctor` show the devices, the pack state and the decision:

```
[gpu-runtime] ggml devices: CPU CPU [cpu] ...; Vulkan Vulkan0 [igpu] Intel(R) Iris(R) Xe Graphics; Vulkan Vulkan1 [gpu] NVIDIA RTX A1000 Laptop GPU | cuda pack: not installed | preference auto (default) -> Vulkan1 (auto: discrete Vulkan GPU)
```

## CUDA pack

NVIDIA users can download CUDA acceleration on demand. The application stays
small, and the NVIDIA libraries are installed only where they are used.

- **Contents:** ggml's CUDA backend built as a loadable ggml module, plus
  NVIDIA's CUDA runtime, cuBLAS and cuBLASLt. CrispEmbed publishes it as
  `crispembed-cuda-backend-<platform>` from the same ggml commit as the
  bundled runtime. The module imports only `ggml-base`, so it registers into
  the shipped CPU+Vulkan runtime.
- **Pinning:** the archive and every file in it are pinned by SHA-256 in
  `scripts/crispembed-runtime-packs-lock.json`. Pin a release with
  `scripts/pin_runtime_pack.py`. The lock's ggml commit must equal the
  runtime lock's, which `scripts/test_runtime_lock.py` checks.
- **Install:** the download resumes after interruptions. The archive is
  verified, extracted into a staging directory, verified again file by file,
  and renamed into place. Packs live in `%LOCALAPPDATA%\com.crispstrobe.crispsorter\runtime-packs\cuda`
  (Linux: `$XDG_DATA_HOME/com.crispstrobe.crispsorter/runtime-packs/cuda`;
  override with `CRISPSORTER_RUNTIME_DIR`).
- **Checks:** installation refuses without an NVIDIA GPU, or when the driver
  is older than the pack's `min_driver`. The message names both versions. At
  start, a pack built for a different ggml commit, or with modified files, is
  reported and not loaded.
- **Removal:** a pack that is loaded is marked and removed at the next start.
- **CLI:**

  ```
  crispsorter runtime status [--memory]
  crispsorter runtime install cuda [--from <archive>]
  crispsorter runtime verify cuda
  crispsorter runtime remove cuda
  crispsorter runtime prefer <auto|cuda|vulkan|cpu>
  ```

- **Licence:** NVIDIA's CUDA EULA (Attachment A) allows redistributing the
  CUDA runtime and cuBLAS libraries as part of an application. They may be
  used only by that application and only on systems with NVIDIA GPUs. The
  pack carries `NVIDIA-NOTICE.txt`, and the Settings card repeats it.

### Why a module and not a CUDA build of the whole runtime

A full CUDA build of CrispEmbed's runtime is about 680 MB, mostly cuBLASLt,
and would be wasted on most machines. Building every ggml backend as a
module (`GGML_BACKEND_DL`) would make CPU a module too. CrispEmbed calls the
CPU backend directly in about 350 places and shares one CPU threadpool. The
hybrid keeps the linked CPU+Vulkan runtime and adds only the CUDA backend as
a module.

### Sizes

These sizes come from a local Windows build with CUDA 13.3 and
`GGML_CUDA_COMPRESSION_MODE=size`, for sm_86 only:

| File | Bytes |
|---|---|
| `ggml-cuda.dll` (sm_86) | 31,233,536 |
| `cublasLt64_13.dll` | 463,655,536 |
| `cublas64_13.dll` | 52,697,712 |
| Archive (zip, deflate 9) | 411,949,247 |

The module links the CUDA runtime statically, so `cudart64_13.dll` is not
needed. It imports only `ggml-base.dll` and cuBLAS. cuBLASLt dominates the
pack whatever the architecture list. CrispEmbed's release job builds
75/80/86/89/120a plus 120 PTX, which makes the module several times larger
than the single-architecture build. The pinned lock entry records the
published sizes.

CrispEmbed's release workflow builds the full architecture list (CI run
49500459871, an unpublished candidate). Sizes are the uploaded artifacts:

| Asset | Bytes |
|---|---|
| `crispembed-cuda-backend-windows-x86_64` | 503,505,672 |
| `crispembed-cuda-backend-linux-x86_64` | 526,586,840 |
| full CUDA runtime, Windows (`windows-x86_64-cuda`) | 681,003,206 |
| full CUDA runtime, Linux (`linux-x86_64-cuda`) | 925,232,626 |
| Vulkan runtime that ships with the app, Windows | 28,361,192 |
