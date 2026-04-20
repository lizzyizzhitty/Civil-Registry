<script lang="ts">
  import "../app.css";
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { isSetup, isAuthenticated } from '$lib/stores/auth';
  import Layout from '$lib/components/Layout.svelte';

  let { children } = $props();
  let checked = $state(false);

  onMount(async () => {
    try {
      const setupDone = await invoke<boolean>('is_setup_complete');
      isSetup.set(setupDone);

      const currentPath = page.url.pathname;

      if (!setupDone) {
        if (currentPath !== '/setup') {
          goto('/setup');
        }
      } else {
        if (!$isAuthenticated && currentPath !== '/login' && currentPath !== '/setup') {
          goto('/login');
        }
      }
    } catch (e) {
      console.error("Initialization error:", e);
    } finally {
      checked = true;
    }
  });

  const isPublicRoute = $derived(page.url.pathname === '/login' || page.url.pathname === '/setup');
</script>

<div class="app-container min-h-screen w-full flex flex-col bg-slate-50">
  {#if checked}
    {#if isPublicRoute}
      {@render children()}
    {:else if $isAuthenticated}
      <Layout>
        {@render children()}
      </Layout>
    {:else}
       <div class="flex items-center justify-center min-h-screen">
          <p class="text-slate-400">Authenticating...</p>
       </div>
    {/if}
  {:else}
    <div class="flex items-center justify-center min-h-screen">
       <p class="text-slate-400 animate-pulse">Initializing Security Layer...</p>
    </div>
  {/if}
</div>

<style>
  :global(body) {
    @apply bg-slate-50 text-slate-900 overflow-hidden;
    font-family: 'Inter', sans-serif;
  }
</style>
