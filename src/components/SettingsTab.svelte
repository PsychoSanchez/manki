<script lang="ts">
  import { getSettings, saveSettings } from "../lib/tauri";
  import type { Settings } from "../lib/types";

  interface Props {
    onSettingsChange?: (s: Settings) => void;
  }
  let { onSettingsChange }: Props = $props();

  let settings = $state<Settings>({
    animations_enabled: true,
    repetition_scheduling_enabled: true,
    difficult_word_frequency: 3,
  });
  let loaded = $state(false);

  export async function load() {
    settings = await getSettings();
    loaded = true;
  }

  async function persist() {
    await saveSettings(settings);
    onSettingsChange?.(settings);
  }
</script>

<div class="mx-auto max-w-sm pt-6">
  {#if !loaded}
    <p class="text-center text-[0.95rem] text-gray-400">Loading…</p>
  {:else}
    <div class="flex flex-col gap-1">
      <h2 class="mb-4 text-[1rem] font-semibold text-gray-700 dark:text-gray-300">Settings</h2>

      <!-- Animations -->
      <label class="flex cursor-pointer items-center justify-between rounded-xl border border-(--color-border) bg-(--color-card-bg) px-4 py-3.5">
        <span class="text-[0.92rem]">Card flip animations</span>
        <input
          type="checkbox"
          class="h-4 w-4 accent-(--color-accent)"
          bind:checked={settings.animations_enabled}
          onchange={persist}
        />
      </label>

      <!-- Repetition scheduling -->
      <label class="flex cursor-pointer items-center justify-between rounded-xl border border-(--color-border) bg-(--color-card-bg) px-4 py-3.5">
        <div>
          <span class="text-[0.92rem]">Spaced repetition scheduling</span>
          <p class="mt-0.5 text-[0.78rem] text-gray-400">
            {settings.repetition_scheduling_enabled
              ? "Only shows cards that are due"
              : "Shows all cards every session"}
          </p>
        </div>
        <input
          type="checkbox"
          class="h-4 w-4 accent-(--color-accent)"
          bind:checked={settings.repetition_scheduling_enabled}
          onchange={persist}
        />
      </label>

      <!-- Difficult word frequency -->
      <div class="rounded-xl border border-(--color-border) bg-(--color-card-bg) px-4 py-3.5">
        <div class="mb-3 flex items-center justify-between">
          <span class="text-[0.92rem]">Difficult word frequency</span>
          <span class="text-[0.88rem] font-semibold text-(--color-accent)">
            {settings.difficult_word_frequency}
          </span>
        </div>
        <input
          type="range"
          min="1"
          max="5"
          step="1"
          class="w-full accent-(--color-accent)"
          bind:value={settings.difficult_word_frequency}
          onchange={persist}
        />
        <div class="mt-1 flex justify-between text-[0.72rem] text-gray-400">
          <span>Less</span>
          <span class="text-center text-[0.72rem] text-gray-400">
            {#if settings.difficult_word_frequency === 1}
              No extra hard cards
            {:else if settings.difficult_word_frequency === 5}
              Double hard cards in session
            {:else}
              +{(settings.difficult_word_frequency - 1) * 25}% extra hard cards
            {/if}
          </span>
          <span>More</span>
        </div>
      </div>
    </div>
  {/if}
</div>
