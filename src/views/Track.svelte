<script lang="ts">
  import NowCard from "../components/NowCard.svelte";
  import ContextTree from "../components/ContextTree.svelte";
  import TodayPanel from "../components/TodayPanel.svelte";
</script>

<div class="track">
  <div class="left">
    <NowCard />
    <ContextTree />
  </div>
  <TodayPanel />
</div>

<style>
  .track {
    height: 100%;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 330px;
    gap: 16px;
    padding: 4px 20px 20px;
  }
  .left { display: grid; grid-template-rows: auto minmax(0, 1fr); gap: 16px; min-height: 0; }
</style>
