<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { goto } from '$app/navigation';
  import { isAuthenticated } from '$lib/stores/auth';
  import { ShieldCheck, Lock, ArrowRight, UserCheck } from 'lucide-svelte';

  let password = '';
  let error = '';
  let loading = false;

  async function handleLogin() {
    loading = true;
    error = '';
    try {
      await invoke('unlock_database', { password });
      isAuthenticated.set(true);
      goto('/dashboard');
    } catch (e) {
      error = 'Access Denied: Invalid master password.';
      console.error(e);
    } finally {
      loading = false;
    }
  }
</script>

<div class="flex flex-col items-center justify-center min-h-screen bg-slate-50 p-6 relative overflow-hidden">
  <!-- Subtle Background Pattern -->
  <div class="absolute inset-0 opacity-[0.03] pointer-events-none">
     <div class="grid grid-cols-6 gap-20">
        {#each Array(30) as _}
           <ShieldCheck size={100} />
        {/each}
     </div>
  </div>

  <div class="w-full max-w-md bg-white rounded-[2.5rem] shadow-2xl border border-slate-200 overflow-hidden relative z-10 transition-all hover:shadow-blue-500/5">
    <div class="bg-blue-700 p-12 text-center text-white relative">
       <div class="absolute top-0 right-0 p-4 opacity-10">
          <Lock size={100} />
       </div>

       <div class="inline-flex items-center space-x-2 bg-blue-800/50 px-4 py-1.5 rounded-full border border-blue-400/30 mb-6">
          <ShieldCheck size={14} class="text-blue-200" />
          <span class="text-[10px] font-bold tracking-[0.2em] uppercase text-blue-100 italic">SECURE GATEWAY</span>
       </div>

       <h1 class="text-3xl font-black tracking-tighter">CIVIL REGISTRY PH</h1>
       <p class="text-blue-100 text-sm mt-2 font-bold uppercase tracking-widest">Birth Records Division</p>
    </div>

    <form on:submit|preventDefault={handleLogin} class="p-12 space-y-8">
      <div class="space-y-4">
        <label for="password" class="text-xs font-black text-slate-400 uppercase tracking-[0.2em] ml-1">Master Password</label>
        <div class="relative">
          <Lock class="absolute left-5 top-1/2 -translate-y-1/2 text-slate-300" size={20} />
          <input
            id="password"
            type="password"
            bind:value={password}
            placeholder="Enter to unlock database"
            class="w-full pl-14 pr-6 py-4 bg-slate-50 border border-slate-200 rounded-[1.5rem] focus:ring-4 focus:ring-blue-500/10 focus:border-blue-500 focus:bg-white outline-none transition-all font-mono font-bold text-lg"
            required
            autofocus
          />
        </div>
      </div>

      {#if error}
        <div class="p-4 bg-red-50 border border-red-100 text-red-600 text-xs font-bold rounded-2xl text-center uppercase tracking-wider animate-bounce">
          {error}
        </div>
      {/if}

      <button
        type="submit"
        disabled={loading}
        class="w-full bg-slate-900 hover:bg-blue-700 text-white font-black py-5 px-4 rounded-[1.5rem] transition-all shadow-xl shadow-slate-200 flex items-center justify-center space-x-3 group active:scale-95"
      >
        <span>{loading ? 'UNLOCKING VAULT...' : 'UNLOCK SYSTEM'}</span>
        <ArrowRight size={20} class="group-hover:translate-x-1 transition-transform" />
      </button>

      <div class="pt-4 flex items-center justify-center space-x-2 text-slate-400">
         <UserCheck size={14} />
         <span class="text-[10px] font-bold uppercase tracking-widest">Authorized Access Only</span>
      </div>
    </form>
  </div>

  <div class="mt-12 text-center">
     <p class="text-slate-400 text-[10px] font-black tracking-[0.4em] uppercase mb-4">100% Offline • AES-256 Encrypted • Hacker-Proof</p>
     <div class="flex justify-center items-center space-x-12">
        <div class="text-[10px] font-bold text-slate-300 uppercase tracking-widest border-t border-slate-200 pt-2">Local Station B-1024</div>
        <div class="text-[10px] font-bold text-slate-300 uppercase tracking-widest border-t border-slate-200 pt-2">V 2.0.0 (OFFLINE)</div>
     </div>
  </div>
</div>
