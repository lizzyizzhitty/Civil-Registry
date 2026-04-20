<script lang="ts">
  import { ShieldCheck, LogOut, Book, FileText, Search, Settings, ShieldAlert } from 'lucide-svelte';
  import { page } from '$app/state';
  import { isAuthenticated } from '$lib/stores/auth';
  import { goto } from '$app/navigation';

  let { children } = $props();

  const navItems = [
    { label: 'Dashboard', icon: Book, href: '/dashboard' },
    { label: 'All Records', icon: FileText, href: '/records' },
    { label: 'Powerful Search', icon: Search, href: '/search' },
    { label: 'Settings & Security', icon: Settings, href: '/settings' },
  ];

  function handleLogout() {
    isAuthenticated.set(false);
    goto('/login');
  }
</script>

<div class="flex h-screen w-full bg-slate-50 overflow-hidden">
  <!-- Sidebar -->
  <aside class="w-72 bg-slate-900 text-white flex flex-col shrink-0 border-r border-slate-800 shadow-2xl z-20">
    <div class="p-8">
      <div class="flex items-center space-x-3 mb-2">
         <div class="w-10 h-10 bg-blue-600 rounded-xl flex items-center justify-center shadow-lg shadow-blue-500/20">
            <ShieldCheck size={24} class="text-white" />
         </div>
         <h1 class="text-xl font-black tracking-tighter">CIVIL REG PH</h1>
      </div>
      <p class="text-[10px] text-slate-500 font-bold uppercase tracking-[0.2em]">Births Division • Offline</p>
    </div>

    <nav class="flex-1 px-4 space-y-1 mt-4">
      {#each navItems as item}
        <a
          href={item.href}
          class="flex items-center space-x-3 px-5 py-3.5 rounded-xl transition-all {page.url.pathname === item.href ? 'bg-blue-600 text-white shadow-lg shadow-blue-600/20' : 'text-slate-400 hover:text-white hover:bg-slate-800'}"
        >
          <item.icon size={20} class={page.url.pathname === item.href ? 'text-white' : 'text-slate-500'} />
          <span class="font-bold text-sm tracking-tight">{item.label}</span>
        </a>
      {/each}
    </nav>

    <div class="p-6 mt-auto">
      <div class="bg-slate-800/50 rounded-2xl p-4 border border-slate-700/50 mb-4">
         <div class="flex items-center space-x-2 mb-2">
            <div class="w-2 h-2 bg-green-500 rounded-full animate-pulse"></div>
            <span class="text-[10px] font-bold text-slate-300 uppercase tracking-widest">SECURE CONNECTION</span>
         </div>
         <p class="text-[11px] text-slate-500 font-medium leading-relaxed italic">"100% Offline and Hacker-proof — no data ever leaves this machine."</p>
      </div>

      <button
        on:click={handleLogout}
        class="flex items-center justify-between px-5 py-4 w-full bg-slate-800 hover:bg-red-900/20 hover:text-red-400 text-slate-300 transition-all rounded-2xl group border border-transparent hover:border-red-900/30"
      >
        <div class="flex items-center space-x-3">
           <LogOut size={18} />
           <span class="font-bold text-sm">Lock Session</span>
        </div>
        <ChevronRight size={16} class="opacity-0 group-hover:opacity-100 transition-opacity" />
      </button>
    </div>
  </aside>

  <!-- Main Content -->
  <main class="flex-1 flex flex-col min-w-0 overflow-auto relative">
    <header class="h-20 bg-white/80 backdrop-blur-md border-b border-slate-200 flex items-center justify-between px-10 shrink-0 sticky top-0 z-10">
      <div class="flex items-center space-x-3">
        <span class="text-xs font-bold text-slate-400 uppercase tracking-widest">Navigation</span>
        <div class="w-1 h-1 bg-slate-300 rounded-full"></div>
        <span class="text-sm font-bold text-slate-800">
          {navItems.find(i => i.href === page.url.pathname)?.label || 'Record Management'}
        </span>
      </div>

      <div class="flex items-center space-x-6">
        <div class="text-right border-r border-slate-100 pr-6 hidden md:block">
          <p class="text-sm font-bold text-slate-800">Local Administrator</p>
          <p class="text-[10px] text-slate-400 font-bold uppercase tracking-tighter">Station: LCR-B1024</p>
        </div>
        <div class="flex items-center space-x-3">
           <div class="w-10 h-10 bg-slate-100 rounded-2xl flex items-center justify-center text-slate-600 font-bold text-sm border border-slate-200 shadow-sm transition-transform hover:scale-105 cursor-pointer">
             AD
           </div>
        </div>
      </div>
    </header>

    <div class="flex-1 p-10 max-w-7xl mx-auto w-full">
      {@render children()}
    </div>

    <!-- Global Offline Badge -->
    <div class="fixed bottom-6 right-8 z-30">
       <div class="flex items-center space-x-2 bg-white/90 backdrop-blur-sm border border-slate-200 px-4 py-2 rounded-full shadow-xl">
          <div class="w-2 h-2 bg-blue-600 rounded-full"></div>
          <span class="text-[10px] font-black text-slate-700 tracking-widest uppercase">SECURE • OFFLINE • HACKER-PROOF</span>
       </div>
    </div>
  </main>
</div>

<script context="module">
  import { ChevronRight } from 'lucide-svelte';
</script>
