import { describe, expect, it } from 'vitest';
import { activeDevice, canInstall, canRemove, cudaPackState, deviceLabel, formatSize, listedDevices, progressPercent, type GpuRuntimeStatus } from './gpuRuntime';

const devices = [
    { backend: 'CPU', name: 'CPU', description: '13th Gen Intel', kind: 'cpu' },
    { backend: 'Vulkan', name: 'Vulkan0', description: 'Intel(R) Iris(R) Xe Graphics', kind: 'igpu' },
    { backend: 'Vulkan', name: 'Vulkan1', description: 'NVIDIA RTX A1000 Laptop GPU', kind: 'gpu' },
];

function status(patch: Partial<GpuRuntimeStatus> = {}, pack: Partial<GpuRuntimeStatus['cuda_pack']> = {}): GpuRuntimeStatus {
    return {
        platform: 'windows-x86_64',
        preference: 'auto',
        preference_source: 'default',
        process: { cuda_pack: { state: 'not_installed' }, devices, registry_available: true, choice: { setting: 'Vulkan1', reason: 'auto: discrete Vulkan GPU' } },
        devices: null,
        cuda_pack: { platform: 'windows-x86_64', available: true, download_bytes: 431_000_000, min_driver: '580.65', installed: false, removal_pending: false, install_dir: 'C:/x', ...pack },
        nvidia: { gpus: [{ name: 'NVIDIA RTX A1000 Laptop GPU', driver_version: '610.60' }], driver_ok: true },
        restart_required: false,
        ...patch,
    };
}

describe('cudaPackState', () => {
    it('offers the pack to NVIDIA users with a new enough driver', () => {
        expect(cudaPackState(status())).toBe('installable');
        expect(canInstall('installable')).toBe(true);
    });
    it('explains missing hardware, old drivers and missing releases', () => {
        expect(cudaPackState(status({ nvidia: { gpus: [] } }))).toBe('no_nvidia');
        expect(cudaPackState(status({ nvidia: { gpus: [{ name: 'GTX', driver_version: '560.94' }], driver_ok: false } }))).toBe('driver_too_old');
        expect(cudaPackState(status({}, { available: false }))).toBe('unavailable');
        expect(cudaPackState(status({ platform: 'macos-arm64' }))).toBe('unsupported_platform');
    });
    it('tracks install, restart, activity and removal', () => {
        expect(cudaPackState(status({}, { installed: true }))).toBe('restart_required');
        const loaded = { cuda_pack: { state: 'loaded' as const, backend: 'CUDA', release: 'v0.17.22' }, devices, registry_available: true, choice: { setting: 'CUDA0', reason: 'auto: CUDA device' } };
        expect(cudaPackState(status({ process: loaded }, { installed: true }))).toBe('active');
        expect(cudaPackState(status({ process: loaded }, { installed: false }))).toBe('removal_pending');
        expect(cudaPackState(status({}, { installed: true, removal_pending: true }))).toBe('removal_pending');
        const skipped = { ...loaded, cuda_pack: { state: 'skipped' as const, reason: 'preference cpu' } };
        expect(cudaPackState(status({ process: skipped }, { installed: true }))).toBe('installed');
        expect(canRemove('active')).toBe(true);
        expect(canRemove('removal_pending')).toBe(false);
    });
    it('surfaces a damaged or incompatible pack as failed and reinstallable', () => {
        expect(cudaPackState(status({}, { installed: false, installed_error: 'built for ggml abc' }))).toBe('failed');
        const failed = { cuda_pack: { state: 'failed' as const, error: 'driver' }, devices, registry_available: true, choice: { setting: 'Vulkan1', reason: '' } };
        expect(cudaPackState(status({ process: failed }, { installed: true }))).toBe('failed');
        expect(canInstall('failed')).toBe(true);
    });
});

describe('device presentation', () => {
    it('lists GPUs before the CPU and finds the active device', () => {
        expect(listedDevices(status()).map((d) => d.name)).toEqual(['Vulkan0', 'Vulkan1', 'CPU']);
        expect(activeDevice(status())).toMatchObject({ name: 'Vulkan1' });
        const cpu = status({ process: { ...status().process!, choice: { setting: 'cpu', reason: 'preference: cpu' } } });
        expect(activeDevice(cpu)).toBe('cpu');
        expect(deviceLabel(devices[2])).toBe('Vulkan1 – NVIDIA RTX A1000 Laptop GPU');
    });
    it('formats sizes and progress', () => {
        expect(formatSize(431_000_000)).toBe('431 MB');
        expect(formatSize(1_234_000_000)).toBe('1.2 GB');
        expect(formatSize(2_500_000)).toBe('2.5 MB');
        expect(formatSize(0)).toBe('');
        expect(progressPercent(50, 200)).toBe(25);
        expect(progressPercent(5, 0)).toBeNull();
        expect(progressPercent(300, 200)).toBe(100);
    });
});
