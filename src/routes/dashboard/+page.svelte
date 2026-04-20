<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { Plus, Book, FileText, Activity, Clock, ChevronRight } from 'lucide-svelte';
  import { goto } from '$app/navigation';

  interface RegistryBook {
    id: String;
    book_number: string;
    year: string;
    page_range: string;
    created_at: string;
  }

  let books: RegistryBook[] = [];
  let stats = { total_books: 0, total_records: 0 };
  let recentRecords: any[] = [];
  let loading = true;
  let showModal = false;

  // New book form
  let newBookNumber = '';
  let newYear = new Date().getFullYear().toString();
  let newPageRange = '';

  async function fetchData() {
    try {
      const [booksList, dbStats] = await Promise.all([
        invoke<RegistryBook[]>('get_registry_books'),
        invoke<any>('get_db_stats')
      ]);
      books = booksList;
      stats = dbStats;

      // Get some recent records from any book (simplifying search for recent across all)
      recentRecords = await invoke('search_records', { query: '' });
      recentRecords = recentRecords.slice(0, 5);
    } catch (e) {
      console.error(e);
    } finally {
      loading = false;
    }
  }

  async function handleAddBook() {
    try {
      await invoke('create_registry_book', {
        bookNumber: newBookNumber,
        year: newYear,
        pageRange: newPageRange
      });
      showModal = false;
      newBookNumber = '';
      newPageRange = '';
      await fetchData();
    } catch (e) {
      alert(e);
    }
  }

  onMount(fetchData);
</script>

<div class="space-y-10">
  <!-- Header -->
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-3xl font-bold text-slate-800 tracking-tight">Registry Dashboard</h1>
      <p class="text-slate-500 font-medium mt-1">Local Civil Registry Office • Birth Division</p>
    </div>

    <div class="flex space-x-4">
      <button
        on:click={() => goto('/search')}
        class="bg-white border border-slate-200 hover:border-blue-400 text-slate-700 font-bold py-2.5 px-6 rounded-lg transition-all shadow-sm"
      >
        Search All
      </button>
      <button
        on:click={() => showModal = true}
        class="bg-blue-700 hover:bg-blue-800 text-white font-bold py-2.5 px-6 rounded-lg flex items-center space-x-2 transition-all shadow-lg shadow-blue-100"
      >
        <Plus size={20} />
        <span>Add New Book</span>
      </button>
    </div>
  </div>

  <!-- Stats Grid -->
  <div class="grid grid-cols-1 md:grid-cols-4 gap-6">
    <div class="bg-white p-6 rounded-2xl border border-slate-200 shadow-sm relative overflow-hidden group">
      <div class="absolute right-0 top-0 w-24 h-24 bg-blue-50 rounded-bl-full -mr-10 -mt-10 group-hover:scale-110 transition-transform"></div>
      <p class="text-[10px] font-bold text-blue-500 uppercase tracking-widest mb-1 relative z-10">System Total</p>
      <h3 class="text-3xl font-bold text-slate-800 relative z-10">{loading ? '...' : stats.total_books}</h3>
      <p class="text-sm font-medium text-slate-500 mt-2">Registry Books</p>
    </div>

    <div class="bg-white p-6 rounded-2xl border border-slate-200 shadow-sm relative overflow-hidden group">
      <div class="absolute right-0 top-0 w-24 h-24 bg-green-50 rounded-bl-full -mr-10 -mt-10 group-hover:scale-110 transition-transform"></div>
      <p class="text-[10px] font-bold text-green-600 uppercase tracking-widest mb-1 relative z-10">Total Registered</p>
      <h3 class="text-3xl font-bold text-slate-800 relative z-10">{loading ? '...' : stats.total_records}</h3>
      <p class="text-sm font-medium text-slate-500 mt-2">Birth Records</p>
    </div>

    <div class="bg-white p-6 rounded-2xl border border-slate-200 shadow-sm relative overflow-hidden group">
      <div class="absolute right-0 top-0 w-24 h-24 bg-purple-50 rounded-bl-full -mr-10 -mt-10 group-hover:scale-110 transition-transform"></div>
      <p class="text-[10px] font-bold text-purple-600 uppercase tracking-widest mb-1 relative z-10">Active Year</p>
      <h3 class="text-3xl font-bold text-slate-800 relative z-10">{new Date().getFullYear()}</h3>
      <p class="text-sm font-medium text-slate-500 mt-2">Current Period</p>
    </div>

    <div class="bg-white p-6 rounded-2xl border border-slate-200 shadow-sm relative overflow-hidden group">
      <div class="absolute right-0 top-0 w-24 h-24 bg-amber-50 rounded-bl-full -mr-10 -mt-10 group-hover:scale-110 transition-transform"></div>
      <p class="text-[10px] font-bold text-amber-600 uppercase tracking-widest mb-1 relative z-10">Security Status</p>
      <h3 class="text-2xl font-bold text-slate-800 relative z-10 uppercase tracking-tight">Encrypted</h3>
      <p class="text-[10px] font-bold text-green-600 mt-2">100% OFFLINE</p>
    </div>
  </div>

  <div class="grid grid-cols-1 lg:grid-cols-3 gap-10">
    <!-- Main Books Section -->
    <div class="lg:col-span-2 space-y-6">
      <div class="flex items-center justify-between">
        <h2 class="text-xl font-bold text-slate-800 flex items-center space-x-2">
          <Book size={20} class="text-blue-700" />
          <span>Registry Books</span>
        </h2>
      </div>

      {#if loading}
        <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
          {#each Array(4) as _}
            <div class="bg-white h-40 rounded-xl border border-slate-100 animate-pulse"></div>
          {/each}
        </div>
      {:else if books.length === 0}
        <div class="bg-white border-2 border-dashed border-slate-200 rounded-2xl p-12 text-center">
          <Book size={48} class="mx-auto text-slate-300 mb-4" />
          <h3 class="text-lg font-medium text-slate-600">No registry books found</h3>
          <p class="text-slate-400 mt-1 mb-6 max-w-xs mx-auto text-sm">Organize birth records by creating physical-equivalent books by year or series.</p>
          <button
            on:click={() => showModal = true}
            class="text-blue-700 font-bold hover:underline bg-blue-50 px-4 py-2 rounded-lg"
          >
            Create Your First Book
          </button>
        </div>
      {:else}
        <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
          {#each books as book}
            <a
              href="/books/{book.id}"
              class="bg-white p-6 rounded-2xl border border-slate-200 shadow-sm hover:border-blue-400 hover:shadow-md transition-all group flex flex-col justify-between"
            >
              <div class="flex justify-between items-start mb-4">
                <div class="p-3 bg-slate-50 rounded-xl text-slate-400 group-hover:text-blue-600 group-hover:bg-blue-50 transition-colors">
                  <Book size={24} />
                </div>
                <span class="text-xs font-bold px-3 py-1 bg-blue-50 text-blue-700 rounded-full">
                  {book.year}
                </span>
              </div>
              <div>
                <h3 class="font-bold text-slate-800 text-xl tracking-tight">Book Series #{book.book_number}</h3>
                <p class="text-sm text-slate-500 mt-1">Allocated Pages: {book.page_range || 'Standard'}</p>
              </div>
              <div class="mt-6 pt-4 border-t border-slate-50 flex items-center justify-between">
                 <span class="text-[10px] text-slate-400 font-bold uppercase tracking-widest">Local Database ID: {book.id.slice(0,5)}</span>
                 <ChevronRight size={20} class="text-slate-300 group-hover:text-blue-600 group-hover:translate-x-1 transition-all" />
              </div>
            </a>
          {/each}
        </div>
      {/if}
    </div>

    <!-- Recent Entries Sidebar -->
    <div class="space-y-6">
      <h2 class="text-xl font-bold text-slate-800 flex items-center space-x-2">
        <Clock size={20} class="text-amber-600" />
        <span>Recent Entries</span>
      </h2>

      <div class="bg-white rounded-2xl border border-slate-200 shadow-sm divide-y divide-slate-100 overflow-hidden">
        {#if loading}
           <div class="p-6 space-y-4">
              {#each Array(3) as _}
                <div class="h-10 bg-slate-50 animate-pulse rounded-lg"></div>
              {/each}
           </div>
        {:else if recentRecords.length === 0}
           <div class="p-8 text-center">
              <Activity size={32} class="mx-auto text-slate-200 mb-2" />
              <p class="text-xs text-slate-400 font-bold uppercase tracking-widest">No recent data</p>
           </div>
        {:else}
           {#each recentRecords as record}
              <div class="p-4 hover:bg-slate-50 transition-colors">
                 <p class="text-xs font-bold text-blue-700 font-mono mb-1">{record.certificate_number}</p>
                 <p class="text-sm font-bold text-slate-800 uppercase truncate">{record.child_last_name}, {record.child_first_name}</p>
                 <div class="flex items-center justify-between mt-2">
                    <span class="text-[10px] font-bold text-slate-400 uppercase">{formatDate(record.created_at)}</span>
                    <button on:click={() => goto(`/records/${record.id}/print`)} class="text-blue-600 text-[10px] font-bold hover:underline">VIEW FORM</button>
                 </div>
              </div>
           {/each}
           <button on:click={() => goto('/search')} class="w-full py-3 text-xs font-bold text-slate-500 hover:text-blue-600 hover:bg-slate-50 transition-colors uppercase tracking-widest">View All Records</button>
        {/if}
      </div>

      <div class="bg-blue-900 rounded-2xl p-6 text-white shadow-xl shadow-blue-200 relative overflow-hidden">
         <div class="absolute right-0 bottom-0 opacity-10">
            <ShieldCheck size={120} />
         </div>
         <h4 class="font-bold text-lg mb-2 relative z-10 text-blue-100">Security Tip</h4>
         <p class="text-xs text-blue-200 leading-relaxed relative z-10">Remember to perform a daily encrypted backup to an external drive for maximum safety.</p>
         <button on:click={() => goto('/settings')} class="mt-4 bg-blue-800 hover:bg-blue-700 text-xs font-bold py-2 px-4 rounded-lg transition-colors relative z-10">Manage Backups</button>
      </div>
    </div>
  </div>
</div>

<!-- Add Book Modal -->
{#if showModal}
  <div class="fixed inset-0 bg-slate-900/60 backdrop-blur-sm flex items-center justify-center z-50 p-4">
    <div class="bg-white w-full max-w-md rounded-2xl shadow-2xl overflow-hidden border border-white/20">
      <div class="p-6 bg-slate-50 border-b border-slate-100 flex items-center justify-between">
        <div>
          <h2 class="text-xl font-bold text-slate-800">New Registry Book</h2>
          <p class="text-xs text-slate-500 font-medium">Create a new entry series</p>
        </div>
        <button on:click={() => showModal = false} class="text-slate-400 hover:text-slate-600 transition-colors p-2 hover:bg-slate-100 rounded-full">
          <Plus class="rotate-45" size={24} />
        </button>
      </div>

      <form on:submit|preventDefault={handleAddBook} class="p-6 space-y-6">
        <div>
          <label class="block text-xs font-bold text-slate-500 uppercase tracking-widest mb-2">Book Number / ID</label>
          <input
            type="text"
            bind:value={newBookNumber}
            placeholder="e.g. 2024-001"
            class="w-full px-4 py-3 bg-slate-50 border border-slate-200 rounded-xl focus:ring-2 focus:ring-blue-500 focus:bg-white outline-none transition-all font-bold"
            required
          />
        </div>

        <div>
          <label class="block text-xs font-bold text-slate-500 uppercase tracking-widest mb-2">Registry Year</label>
          <input
            type="number"
            bind:value={newYear}
            class="w-full px-4 py-3 bg-slate-50 border border-slate-200 rounded-xl focus:ring-2 focus:ring-blue-500 focus:bg-white outline-none transition-all font-bold"
            required
          />
        </div>

        <div>
          <label class="block text-xs font-bold text-slate-500 uppercase tracking-widest mb-2">Page Range (Optional)</label>
          <input
            type="text"
            bind:value={newPageRange}
            placeholder="e.g. 1-500"
            class="w-full px-4 py-3 bg-slate-50 border border-slate-200 rounded-xl focus:ring-2 focus:ring-blue-500 focus:bg-white outline-none transition-all"
          />
        </div>

        <div class="pt-4 flex space-x-3">
          <button
            type="button"
            on:click={() => showModal = false}
            class="flex-1 bg-slate-100 hover:bg-slate-200 text-slate-700 font-bold py-3.5 rounded-xl transition-colors"
          >
            Cancel
          </button>
          <button
            type="submit"
            class="flex-1 bg-blue-700 hover:bg-blue-800 text-white font-bold py-3.5 rounded-xl shadow-lg shadow-blue-100 transition-all"
          >
            Initialize Book
          </button>
        </div>
      </form>
    </div>
  </div>
{/if}

<script context="module" lang="ts">
  export function formatDate(d: string | null) {
    if (!d) return 'N/A';
    try {
      const date = new Date(d);
      return date.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
    } catch {
      return d;
    }
  }
</script>
