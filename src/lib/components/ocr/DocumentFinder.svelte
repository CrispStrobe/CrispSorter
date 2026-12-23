<script lang="ts">
  import { Files, LoaderCircle, X } from "lucide-svelte";
  import type { PageDocument } from "$lib/ocr/documents";

  let { documents, selectedIds, pageCount, running = false, disabled = false, onfind, onselect, onclear }: {
    documents: PageDocument[] | null; selectedIds: string[]; pageCount: number;
    running?: boolean; disabled?: boolean;
    onfind: () => void; onselect: (document: PageDocument) => void; onclear: () => void;
  } = $props();
  const chosen = (document: PageDocument) =>
    document.pageIds.length === selectedIds.length && document.pageIds.every((id) => selectedIds.includes(id));
</script>

<section class="document-finder" aria-label="Documents in this stack">
  <div class="head">
    <button class="find" onclick={onfind} disabled={disabled || running || pageCount < 2}
      title="Suggest where each document starts. Pages are not changed.">
      {#if running}<LoaderCircle size={13} class="spin" /> Finding documents…{:else}<Files size={13} /> Find documents{/if}
    </button>
    {#if documents}<button class="clear" onclick={onclear} disabled={disabled} aria-label="Clear found documents"><X size={13} /></button>{/if}
  </div>
  {#if documents}
    <ul>
      {#each documents as document, i (document.pageIds[0])}
        <li><button aria-pressed={chosen(document)} disabled={disabled} onclick={() => onselect(document)}
          title="Select these pages, for example to export them as one file">
          <strong>Document {i + 1}</strong><span>{document.pageIds.length === 1 ? "Page" : "Pages"} {document.label}</span>
        </button></li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .document-finder { padding: 7px 10px; border-top: 1px solid var(--line); flex: none; font-size: 11px; }
  .head { display: flex; gap: 4px; }
  button { font: inherit; color: inherit; background: transparent; border: 1px solid var(--line); border-radius: 6px; cursor: pointer; }
  button:disabled { opacity: 0.5; cursor: default; }
  button:focus-visible { outline: 2px solid var(--accent, currentColor); outline-offset: 1px; }
  .find { flex: 1; display: flex; align-items: center; justify-content: center; gap: 5px; padding: 5px 8px; }
  .clear { display: grid; place-items: center; padding: 4px 6px; }
  ul { list-style: none; margin: 6px 0 0; padding: 0; max-height: 150px; overflow-y: auto; display: grid; gap: 3px; }
  li button { width: 100%; display: flex; justify-content: space-between; gap: 8px; padding: 4px 8px; text-align: left; }
  li button[aria-pressed="true"] { border-color: var(--accent, currentColor); }
  li span { opacity: 0.75; overflow-wrap: anywhere; text-align: right; }
  @media (pointer: coarse) { .find, .clear, li button { min-height: 44px; } }
</style>
