<script lang="ts">
  import Hero from "../components/Hero.svelte";
  import Strata from "../components/Strata.svelte";
  import ContextTable from "../components/ContextTable.svelte";
</script>

<div class="track">
  <div class="top">
    <Hero />
    <Strata />
  </div>
  <ContextTable />
</div>

<style>
  .track {
    height: 100%;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 34px;
    padding: 30px 48px 0 56px;
  }
  .top { display: grid; grid-template-columns: minmax(0, 1fr) minmax(300px, 400px); gap: 56px; }
</style>
