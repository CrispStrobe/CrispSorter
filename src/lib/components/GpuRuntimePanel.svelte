<script lang="ts">
    // GPU acceleration: ggml devices CrispEmbed registered, the device it uses,
    // the device preference and the optional NVIDIA CUDA pack.
    import { onMount, onDestroy } from 'svelte';
    import { invoke } from '@tauri-apps/api/core';
    import { listen, type UnlistenFn } from '@tauri-apps/api/event';
    import { Loader2, RefreshCw, Download, Trash2 } from 'lucide-svelte';
    import { i18n } from '../i18n.svelte';
    import {
        DEVICE_PREFERENCES, activeDevice, canInstall, canRemove, cudaPackState, deviceLabel, formatSize,
        listedDevices, progressPercent, type DevicePreference, type GpuRuntimeStatus,
    } from '../gpuRuntime';

    const t = $derived(i18n.t.settings.gpu_runtime);
    let status = $state<GpuRuntimeStatus | null>(null);
    let error = $state('');
    let busy = $state(false);
    let progress = $state<number | null>(null);
    let unlisten: UnlistenFn | null = null;

    const packState = $derived(status ? cudaPackState(status) : null);
    const devices = $derived(status ? listedDevices(status) : []);
    const active = $derived(status ? activeDevice(status) : null);

    async function refresh(withMemory = false) {
        error = '';
        try {
            status = await invoke<GpuRuntimeStatus>('gpu_runtime_status', { withMemory });
        } catch (e: any) {
            error = String(e?.message ?? e);
        }
    }

    async function run(command: string, args: Record<string, unknown> = {}) {
        busy = true;
        error = '';
        try {
            status = await invoke<GpuRuntimeStatus>(command, args);
        } catch (e: any) {
            error = String(e?.message ?? e);
        } finally {
            busy = false;
            progress = null;
        }
    }

    function stateText(): string {
        if (!status || !packState) return '';
        const key = `cuda_state_${packState}` as keyof typeof t;
        const text = String(t[key] ?? '');
        return text
            .replace('{driver}', status.nvidia.gpus[0]?.driver_version ?? '?')
            .replace('{min}', status.cuda_pack.min_driver ?? '?');
    }

    function kindText(kind: string): string {
        if (kind === 'gpu') return t.kind_gpu;
        if (kind === 'igpu') return t.kind_igpu;
        if (kind === 'cpu') return t.kind_cpu;
        return kind;
    }

    onMount(async () => {
        unlisten = await listen<{ downloaded: number; total: number }>('gpu-runtime-progress', (event) => {
            progress = progressPercent(event.payload.downloaded, event.payload.total);
        });
        await refresh();
    });
    onDestroy(() => unlisten?.());
</script>

<div class="section-card">
    <div style="display:flex; align-items:center; justify-content:space-between; gap:8px;">
        <strong>{t.title}</strong>
        <button class="action-btn" onclick={() => refresh(true)} disabled={busy} title={t.refresh}>
            <RefreshCw size={14} /> {t.refresh}
        </button>
    </div>
    <p class="hint">{t.hint}</p>

    {#if error}
        <div style="color:#fca5a5; font-size:0.82rem; margin:6px 0;">{error}</div>
    {/if}

    {#if status}
        <div style="font-size:0.85rem; margin:8px 0 4px; font-weight:600;">{t.devices}</div>
        {#if devices.length === 0}
            <p class="hint">{t.no_devices}</p>
        {:else}
            <ul style="margin:0 0 8px; padding-left:18px; font-size:0.85rem;">
                {#each devices as device (device.name)}
                    <li>
                        {deviceLabel(device)} <span style="color:#a1a1aa;">({device.backend}, {kindText(device.kind)}{device.memory_total ? `, ${formatSize(device.memory_total)}` : ''})</span>
                        {#if active !== 'cpu' && active?.name === device.name}
                            <strong style="color:#22c55e;"> · {t.active}</strong>
                        {/if}
                    </li>
                {/each}
            </ul>
            {#if active === 'cpu'}<p class="hint">{t.in_use_cpu}</p>{/if}
        {/if}

        <label style="display:flex; gap:8px; align-items:center; font-size:0.85rem; margin:6px 0;">
            {t.preference}
            <select value={status.preference} disabled={busy || status.preference_source === 'env'}
                onchange={(e) => run('gpu_runtime_set_preference', { device: (e.currentTarget as HTMLSelectElement).value as DevicePreference })}>
                {#each DEVICE_PREFERENCES as pref}
                    <option value={pref}>{t[`pref_${pref}` as keyof typeof t]}</option>
                {/each}
            </select>
        </label>
        {#if status.preference_source === 'env'}<p class="hint">{t.pref_env}</p>{/if}

        {#if packState !== 'unsupported_platform'}
            <div style="margin-top:12px; padding-top:10px; border-top:1px solid rgba(255,255,255,0.08);">
                <strong style="font-size:0.9rem;">{t.cuda_title}</strong>
                <p class="hint">{t.cuda_desc}</p>
                <p style="font-size:0.85rem; margin:4px 0;">{stateText()}
                    {#if packState === 'failed'}<code>{status.cuda_pack.installed_error ?? status.process?.cuda_pack.error}</code>{/if}
                </p>
                <div style="display:flex; gap:8px; align-items:center; flex-wrap:wrap;">
                    {#if packState && canInstall(packState)}
                        <button class="action-btn primary" disabled={busy} onclick={() => run('gpu_runtime_install_cuda')}>
                            {#if busy}<Loader2 size={14} class="spin" /> {t.cuda_downloading}{#if progress !== null} {progress} %{/if}
                            {:else}<Download size={14} /> {t.cuda_install} ({formatSize(status.cuda_pack.download_bytes)}){/if}
                        </button>
                    {/if}
                    {#if packState && canRemove(packState)}
                        <button class="action-btn" disabled={busy} onclick={() => run('gpu_runtime_remove_cuda')}>
                            <Trash2 size={14} /> {t.cuda_remove}
                        </button>
                    {/if}
                </div>
                {#if status.restart_required || packState === 'restart_required' || packState === 'removal_pending'}
                    <p class="hint" style="color:#fbbf24;">{t.restart_hint}</p>
                {/if}
                {#if status.cuda_pack.available || status.cuda_pack.installed}
                    <p class="hint" style="font-size:0.75rem;">{t.cuda_notice}</p>
                {/if}
            </div>
        {/if}
    {:else if !error}
        <Loader2 size={14} class="spin" />
    {/if}
</div>
