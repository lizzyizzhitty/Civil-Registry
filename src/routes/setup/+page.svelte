<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { isSetup, isAuthenticated } from '$lib/stores/auth';
  import { ShieldAlert, ShieldCheck, Lock, Info } from 'lucide-svelte';

  let password = $state('');
  let confirmPassword = $state('');
  let error = $state('');
  let loading = $state(false);

  async function handleSetup() {
    if (password !== confirmPassword) {
      error = 'Passwords do not match';
      return;
    }
    if (password.length < 12) {
      error = 'Security Recommendation: Use at least 12 characters for your Master Password.';
      return;
    }

    loading = true;
    error = '';
    try {
      await invoke('setup_database', { password });
      isSetup.set(true);
      isAuthenticated.set(true);
      goto('/dashboard');
    } catch (e) {
      error = String(e);
    } finally {
      loading = false;
    }
  }
</script>

<div class="flex flex-col items-center justify-center min-h-screen bg-slate-900 p-6 relative overflow-hidden">
  <!-- Background Decorations -->
  <div class="absolute top-0 left-0 w-full h-1 bg-gradient-to-r from-blue-600 via-blue-400 to-blue-600 opacity-50"></div>
  <div class="absolute -top-24 -left-24 w-96 h-96 bg-blue-600/10 rounded-full blur-3xl"></div>
  <div class="absolute -bottom-24 -right-24 w-96 h-96 bg-blue-400/5 rounded-full blur-3xl"></div>

  <div class="w-full max-w-lg bg-white rounded-3xl shadow-2xl overflow-hidden border border-white/10 relative z-10">
    <div class="bg-blue-700 p-10 text-white text-center relative overflow-hidden">
      <div class="absolute top-0 right-0 p-4 opacity-10">
        <ShieldCheck size={120} />
      </div>

      <div class="inline-flex items-center space-x-2 bg-blue-800/50 px-4 py-1.5 rounded-full border border-blue-400/30 mb-6">
        <ShieldCheck size={14} class="text-blue-200" />
        <span class="text-[10px] font-bold tracking-[0.2em] uppercase text-blue-100">SYSTEM INITIALIZATION</span>
      </div>

      <h1 class="text-3xl font-extrabold tracking-tight">Civil Registry PH</h1>
      <p class="text-blue-100/80 mt-2 font-medium">Birth Records Management System</p>
    </div>

    <div class="p-10 space-y-8">
      <div class="space-y-2">
        <h2 class="text-xl font-bold text-slate-800">Set Your Master Password</h2>
        <p class="text-sm text-slate-500 leading-relaxed">This password is used to generate the <strong>AES-256 encryption key</strong> for your local database. Without it, your data is completely unreadable.</p>
      </div>

      <form onsubmit={handleSetup} class="space-y-5">
        <div class="space-y-2">
          <label for="password" class="text-xs font-bold text-slate-500 uppercase tracking-widest">Create Master Password</label>
          <div class="relative">
            <Lock class="absolute left-4 top-1/2 -translate-y-1/2 text-slate-400" size={18} />
            <input
              id="password"
              type="password"
              bind:value={password}
              placeholder="Min. 12 characters recommended"
              class="w-full pl-12 pr-4 py-3.5 bg-slate-50 border border-slate-200 rounded-2xl focus:ring-2 focus:ring-blue-500 focus:bg-white outline-none transition-all font-mono"
              required
            />
          </div>
        </div>

        <div class="space-y-2">
          <label for="confirmPassword" class="text-xs font-bold text-slate-500 uppercase tracking-widest">Confirm Password</label>
          <div class="relative">
            <Lock class="absolute left-4 top-1/2 -translate-y-1/2 text-slate-400" size={18} />
            <input
              id="confirmPassword"
              type="password"
              bind:value={confirmPassword}
              placeholder="Repeat your password"
              class="w-full pl-12 pr-4 py-3.5 bg-slate-50 border border-slate-200 rounded-2xl focus:ring-2 focus:ring-blue-500 focus:bg-white outline-none transition-all font-mono"
              required
            />
          </div>
        </div>

        {#if error}
          <div class="p-4 bg-red-50 border border-red-100 text-red-600 text-sm rounded-xl flex items-start space-x-3">
            <ShieldAlert size={18} class="shrink-0 mt-0.5" />
            <span class="font-medium">{error}</span>
          </div>
        {/if}

        <button
          type="submit"
          disabled={loading}
          class="w-full bg-blue-700 hover:bg-blue-800 text-white font-bold py-4 px-4 rounded-2xl transition-all shadow-lg shadow-blue-200 disabled:opacity-50 flex items-center justify-center space-x-2"
        >
          <span>{loading ? 'Initializing Secure Vault...' : 'Initialize & Unlock System'}</span>
        </button>
      </form>

      <div class="pt-6 border-t border-slate-100">
        <div class="flex items-start space-x-3 p-4 bg-amber-50 rounded-2xl border border-amber-100">
          <Info size={20} class="text-amber-600 shrink-0 mt-0.5" />
          <p class="text-xs text-amber-800 leading-relaxed">
            <strong>CRITICAL SECURITY NOTICE:</strong> This application is 100% offline. There is no "Forgot Password" feature because your password is never stored or sent anywhere. <strong>If you lose this password, all registry records will be permanently inaccessible.</strong>
          </p>
        </div>
      </div>
    </div>
  </div>

  <p class="mt-8 text-slate-500 text-[10px] font-bold tracking-[0.3em] uppercase">100% Offline • Hacker-Proof • AES-256 Encrypted</p>
</div>
