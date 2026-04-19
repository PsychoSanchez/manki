<script lang="ts">
  import { onMount } from "svelte";
  import SearchTab from "./components/SearchTab.svelte";
  import HistoryTab from "./components/HistoryTab.svelte";
  import RepetitionTab from "./components/RepetitionTab.svelte";
  import SettingsTab from "./components/SettingsTab.svelte";
  import { getSettings } from "./lib/tauri";
  import type { Settings } from "./lib/types";

  type Tab = "search" | "history" | "repetition" | "settings";

  interface RepetitionTabRef {
    load: () => Promise<void>;
  }
  interface SettingsTabRef {
    load: () => Promise<void>;
  }

  let activeTab = $state<Tab>("search");
  let animationsEnabled = $state(true);

  let historyTab = $state<HistoryTab | null>(null);
  let repetitionTab = $state<RepetitionTabRef | null>(null);
  let settingsTab = $state<SettingsTabRef | null>(null);

  onMount(async () => {
    try {
      const s = await getSettings();
      animationsEnabled = s.animations_enabled;
    } catch {
      // leave default
    }
  });

  function handleSettingsChange(s: Settings) {
    animationsEnabled = s.animations_enabled;
  }

  function switchTab(tab: Tab) {
    activeTab = tab;
    if (tab === "history") historyTab?.load();
    if (tab === "repetition") repetitionTab?.load();
    if (tab === "settings") settingsTab?.load();
  }

  const tabLabels: Record<Tab, string> = {
    search: "Search",
    history: "History",
    repetition: "Review",
    settings: "Settings",
  };
</script>

<div
  class="flex h-full flex-col overflow-hidden bg-[#0e0d0b] text-[#e4dece]"
  class:no-animations={!animationsEnabled}
>
  <!-- Tab navigation -->
  <nav class="flex shrink-0 border-b border-[#2a2720] bg-[#0e0d0b]">
    {#each (["search", "history", "repetition", "settings"] as Tab[]) as tab}
      <button
        onclick={() => switchTab(tab)}
        class="flex-1 cursor-pointer border-b-[2px] border-transparent bg-transparent px-0 py-3.5 font-['DM_Mono'] text-[0.75rem] tracking-[0.1em] uppercase text-[#7a6e5e] transition-colors duration-150 hover:text-[#a89880]"
        class:border-b-[color:var(--color-accent)]={activeTab === tab}
        class:text-[color:var(--color-accent)]={activeTab === tab}
      >
        {tabLabels[tab]}
      </button>
    {/each}
  </nav>

  <!-- Tab panels -->
  <main class="relative flex-1 overflow-hidden">
    <div class="h-full p-5" class:hidden={activeTab !== "search"}>
      <SearchTab />
    </div>
    <div class="h-full p-5" class:hidden={activeTab !== "history"}>
      <HistoryTab bind:this={historyTab} />
    </div>
    <div class="h-full p-5" class:hidden={activeTab !== "repetition"}>
      <RepetitionTab bind:this={repetitionTab} active={activeTab === "repetition"} />
    </div>
    <div class="h-full overflow-y-auto p-5" class:hidden={activeTab !== "settings"}>
      <SettingsTab bind:this={settingsTab} onSettingsChange={handleSettingsChange} />
    </div>
  </main>
</div>
