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

<div class="mx-auto max-w-sm pt-4">
  {#if !loaded}
    <p class="text-center font-['DM_Mono'] text-[0.88rem] text-[#7a6e5e]">Loading…</p>
  {:else}
    <div class="flex flex-col">
      <div class="mb-6 border-b border-[#2a2720] pb-4">
        <h2 class="font-['Cormorant_Garamond'] text-[1.6rem] font-semibold text-[#e4dece]">
          Settings
        </h2>
      </div>

      <div class="flex flex-col">
        <!-- Animations -->
        <label class="flex cursor-pointer items-center justify-between border-b border-[#2a2720] py-4">
          <span class="font-['Lora'] text-[0.95rem] text-[#e4dece]">Card flip animations</span>
          <input
            type="checkbox"
            class="h-4 w-4 accent-[#c8a84b]"
            bind:checked={settings.animations_enabled}
            onchange={persist}
          />
        </label>

        <!-- Repetition scheduling -->
        <label class="flex cursor-pointer items-center justify-between border-b border-[#2a2720] py-4">
          <div>
            <span class="font-['Lora'] text-[0.95rem] text-[#e4dece]">Spaced repetition scheduling</span>
            <p class="mt-0.5 font-['DM_Mono'] text-[0.8rem] text-[#7a6e5e]">
              {settings.repetition_scheduling_enabled
                ? "Only shows cards that are due"
                : "Shows all cards every session"}
            </p>
          </div>
          <input
            type="checkbox"
            class="h-4 w-4 accent-[#c8a84b]"
            bind:checked={settings.repetition_scheduling_enabled}
            onchange={persist}
          />
        </label>

        <!-- Difficult word frequency -->
        <div class="border-b border-[#2a2720] py-4">
          <div class="mb-3 flex items-center justify-between">
            <span class="font-['Lora'] text-[0.95rem] text-[#e4dece]">Difficult word frequency</span>
            <span class="font-['DM_Mono'] text-[0.85rem] text-[color:var(--color-accent)]">
              {settings.difficult_word_frequency}
            </span>
          </div>
          <input
            type="range"
            min="1"
            max="5"
            step="1"
            class="w-full accent-[#c8a84b]"
            bind:value={settings.difficult_word_frequency}
            onchange={persist}
          />
          <div class="mt-2 flex justify-between font-['DM_Mono'] text-[0.75rem] text-[#5a5040]">
            <span>Less</span>
            <span>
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
    </div>
  {/if}
</div>
