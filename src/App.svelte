<script lang="ts">
  import SearchTab from "./components/SearchTab.svelte";
  import HistoryTab from "./components/HistoryTab.svelte";
  import RepetitionTab from "./components/RepetitionTab.svelte";

  type Tab = "search" | "history" | "repetition";

  let activeTab = $state<Tab>("search");

  let historyTab = $state<HistoryTab | null>(null);
  let repetitionTab = $state<RepetitionTab | null>(null);

  function switchTab(tab: Tab) {
    activeTab = tab;
    if (tab === "history") historyTab?.load();
    if (tab === "repetition") repetitionTab?.load();
  }
</script>

<div class="flex h-full flex-col overflow-hidden bg-gray-100 text-gray-900 dark:bg-[#13131e] dark:text-gray-100">
  <!-- Tab navigation -->
  <nav class="flex shrink-0 border-b border-(--color-border) bg-(--color-card-bg)">
    {#each (["search", "history", "repetition"] as Tab[]) as tab}
      <button
        onclick={() => switchTab(tab)}
        class="flex-1 cursor-pointer border-b-[3px] border-transparent bg-transparent px-0 py-3 font-[inherit] text-[0.9rem] text-gray-400 capitalize transition-colors duration-150 hover:text-gray-600"
        class:border-b-[color:var(--color-accent)]={activeTab === tab}
        class:text-[color:var(--color-accent)]={activeTab === tab}
        class:font-semibold={activeTab === tab}
      >
        {tab}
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
      <RepetitionTab bind:this={repetitionTab} />
    </div>
  </main>
</div>
