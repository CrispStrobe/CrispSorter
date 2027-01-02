// GPU runtime status (gpu_runtime_status command) and the pure decisions the
// Settings panel makes from it. Kept free of Svelte/Tauri so vitest covers it.

export type DevicePreference = 'auto' | 'cuda' | 'vulkan' | 'cpu';
export const DEVICE_PREFERENCES: DevicePreference[] = ['auto', 'cuda', 'vulkan', 'cpu'];

export interface GgmlDevice {
    backend: string;
    name: string;
    description: string;
    kind: 'cpu' | 'gpu' | 'igpu' | 'accel' | 'other' | string;
    memory_total?: number | null;
}

export interface PackActivation {
    state: 'not_installed' | 'skipped' | 'loaded' | 'failed' | 'unsupported';
    reason?: string;
    backend?: string;
    release?: string;
    error?: string;
}

export interface CudaPackStatus {
    platform: string;
    available: boolean;
    asset?: string | null;
    release?: string | null;
    download_bytes?: number | null;
    cuda?: string | null;
    min_driver?: string | null;
    installed: boolean;
    installed_release?: string | null;
    installed_error?: string | null;
    removal_pending: boolean;
    lock_error?: string | null;
    install_dir: string;
}

export interface GpuRuntimeStatus {
    platform: string;
    preference: DevicePreference;
    preference_source: 'env' | 'saved' | 'default';
    process: {
        cuda_pack: PackActivation;
        devices: GgmlDevice[];
        registry_available: boolean;
        choice: { setting: string | null; reason: string };
    } | null;
    devices: GgmlDevice[] | null;
    cuda_pack: CudaPackStatus;
    nvidia: { gpus: { name: string; driver_version: string; memory_mib?: number | null }[]; error?: string | null; driver_ok?: boolean | null };
    restart_required: boolean;
}

/** What the CUDA pack card shows, most specific first. */
export type CudaPackState =
    | 'unsupported_platform' // no NVIDIA path on this OS (macOS) or no registry
    | 'active'               // loaded in this process
    | 'failed'               // installed but did not load
    | 'removal_pending'      // removed, restart to finish
    | 'restart_required'     // installed, not loaded yet
    | 'installed'            // installed, skipped by preference
    | 'no_nvidia'            // nothing to offer
    | 'unavailable'          // NVIDIA present, but no pack for this build/platform
    | 'driver_too_old'
    | 'installable';

export function cudaPackState(s: GpuRuntimeStatus): CudaPackState {
    if (s.platform.startsWith('macos') || s.process?.registry_available === false) return 'unsupported_platform';
    const loaded = s.process?.cuda_pack.state === 'loaded';
    if (s.cuda_pack.removal_pending || (loaded && !s.cuda_pack.installed)) return 'removal_pending';
    if (loaded) return 'active';
    if (s.cuda_pack.installed_error) return 'failed';
    if (s.cuda_pack.installed) {
        const state = s.process?.cuda_pack.state;
        if (state === 'failed') return 'failed';
        if (state === 'skipped') return 'installed';
        return 'restart_required';
    }
    if (s.nvidia.gpus.length === 0) return 'no_nvidia';
    if (!s.cuda_pack.available) return 'unavailable';
    if (s.nvidia.driver_ok === false) return 'driver_too_old';
    return 'installable';
}

export function canInstall(state: CudaPackState): boolean {
    return state === 'installable' || state === 'failed';
}

export function canRemove(state: CudaPackState): boolean {
    return state === 'active' || state === 'failed' || state === 'restart_required' || state === 'installed';
}

/** Megabytes as people read them on a download button (decimal, no fraction above 10). */
export function formatSize(bytes: number | null | undefined): string {
    if (!bytes || bytes <= 0) return '';
    const mb = bytes / 1_000_000;
    if (mb >= 1000) return `${(mb / 1000).toFixed(1)} GB`;
    return mb >= 10 ? `${Math.round(mb)} MB` : `${mb.toFixed(1)} MB`;
}

export function deviceLabel(d: GgmlDevice): string {
    const desc = d.description && d.description !== d.name ? ` – ${d.description}` : '';
    return `${d.name}${desc}`;
}

/** Devices to list: this process's registry, CPU last. */
export function listedDevices(s: GpuRuntimeStatus): GgmlDevice[] {
    const devices = s.devices ?? s.process?.devices ?? [];
    return [...devices].sort((a, b) => Number(a.kind === 'cpu') - Number(b.kind === 'cpu'));
}

/** The device CrispEmbed was told to use, matched back to a listed device. */
export function activeDevice(s: GpuRuntimeStatus): GgmlDevice | 'cpu' | null {
    const setting = s.process?.choice.setting;
    if (!setting) return null;
    if (setting.toLowerCase() === 'cpu') return 'cpu';
    return listedDevices(s).find((d) => d.name.toLowerCase().startsWith(setting.toLowerCase())) ?? null;
}

/** Download progress 0..100, or null when the total is unknown. */
export function progressPercent(downloaded: number, total: number): number | null {
    if (!total || total <= 0) return null;
    return Math.min(100, Math.max(0, Math.floor((downloaded / total) * 100)));
}
