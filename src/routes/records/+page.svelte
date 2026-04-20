<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { Search, FileText, Filter, MoreVertical, Printer, ChevronRight, User, Plus } from 'lucide-svelte';
  import { goto } from '$app/navigation';

  let records: any[] = [];
  let loading = true;
  let searchTerm = '';

  async function fetchAllRecords() {
    try {
      // search_records with empty query gets all (based on our impl)
      records = await invoke('search_records', { query: '' });
    } catch (e) {
      console.error(e);
    } finally {
      loading = false;
    }
  }

  const filteredRecords = $derived(
    records.filter(r =>
      `${r.child_first_name} ${r.child_last_name}`.toLowerCase().includes(searchTerm.toLowerCase()) ||
      r.certificate_number.toLowerCase().includes(searchTerm.toLowerCase())
    )
  );

  onMount(fetchAllRecords);
</script>

<div class="space-y-8">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-3xl font-bold text-slate-800 tracking-tight">All Birth Records</h1>
      <p class="text-slate-500 font-medium mt-1">Master list of all registered births across all books</p>
    </div>
  </div>

  <div class="bg-white p-6 rounded-2xl border border-slate-200 shadow-sm flex items-center space-x-6">
    <div class="flex-1 relative">
      <Search class="absolute left-4 top-1/2 -translate-y-1/2 text-slate-400" size={20} />
      <input
        type="text"
        bind:value={searchTerm}
        placeholder="Quick filter by child name or certificate number..."
        class="w-full pl-12 pr-4 py-3 bg-slate-50 border border-slate-200 rounded-xl focus:ring-2 focus:ring-blue-500 focus:bg-white outline-none transition-all font-medium"
      />
    </div>
    <div class="flex items-center space-x-3">
        <button class="flex items-center space-x-2 px-5 py-3 border border-slate-200 rounded-xl hover:bg-slate-50 text-slate-600 font-bold text-sm transition-all">
          <Filter size={18} />
          <span>Advanced Filters</span>
        </button>
    </div>
  </div>

  <div class="bg-white rounded-2xl border border-slate-200 shadow-sm overflow-hidden">
    <div class="overflow-x-auto">
      <table class="w-full text-left border-collapse">
        <thead>
          <tr class="bg-slate-50/50 border-b border-slate-100 text-[10px] font-black text-slate-400 uppercase tracking-[0.2em]">
            <th class="px-8 py-5">Cert. Number</th>
            <th class="px-8 py-5">Full Name of Child</th>
            <th class="px-8 py-5">Sex</th>
            <th class="px-8 py-5">Date of Birth</th>
            <th class="px-8 py-5">Registration</th>
            <th class="px-8 py-5 text-right">Actions</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-50">
          {#if loading}
            {#each Array(5) as _}
              <tr class="animate-pulse">
                <td colspan="6" class="px-8 py-6"><div class="h-4 bg-slate-100 rounded-full w-full"></div></td>
              </tr>
            {/each}
          {:else if filteredRecords.length === 0}
            <tr>
              <td colspan="6" class="px-8 py-20 text-center">
                 <div class="max-w-xs mx-auto">
                    <FileText size={48} class="mx-auto text-slate-200 mb-4" />
                    <p class="text-slate-400 font-bold uppercase tracking-widest text-xs">No records found</p>
                    <p class="text-slate-400 text-sm mt-1">Try adjusting your search criteria or add a new record.</p>
                 </div>
              </td>
            </tr>
          {:else}
            {#each filteredRecords as record}
              <tr class="hover:bg-blue-50/30 transition-colors group cursor-default">
                <td class="px-8 py-5">
                   <span class="font-mono text-xs font-black text-blue-700 bg-blue-50 px-2 py-1 rounded-md">{record.certificate_number}</span>
                </td>
                <td class="px-8 py-5">
                  <div class="flex items-center space-x-3">
                     <div class="w-8 h-8 rounded-lg bg-slate-100 flex items-center justify-center text-slate-400 group-hover:bg-white group-hover:text-blue-500 transition-colors">
                        <User size={16} />
                     </div>
                     <p class="font-bold text-slate-700 text-sm uppercase">{record.child_last_name}, {record.child_first_name} {record.child_middle_name || ''}</p>
                  </div>
                </td>
                <td class="px-8 py-5">
                  <span class="text-[10px] font-black px-2.5 py-1 rounded-full uppercase tracking-tighter {record.sex === 'MALE' ? 'bg-blue-100 text-blue-700' : 'bg-pink-100 text-pink-700'}">
                    {record.sex}
                  </span>
                </td>
                <td class="px-8 py-5 text-sm font-medium text-slate-600 italic">{record.date_of_birth}</td>
                <td class="px-8 py-5 text-sm font-bold text-slate-400 tracking-tight">{record.date_of_registration}</td>
                <td class="px-8 py-5 text-right">
                  <div class="flex items-center justify-end space-x-1 opacity-0 group-hover:opacity-100 transition-opacity">
                    <button
                      on:click={() => goto(`/records/${record.id}/print`)}
                      class="p-2.5 text-slate-400 hover:text-blue-600 hover:bg-white hover:shadow-sm rounded-xl transition-all"
                      title="Print Certificate"
                    >
                      <Printer size={18} />
                    </button>
                    <button class="p-2.5 text-slate-400 hover:text-slate-600 hover:bg-white hover:shadow-sm rounded-xl transition-all">
                      <MoreVertical size={18} />
                    </button>
                  </div>
                </td>
              </tr>
            {/each}
          {/if}
        </tbody>
      </table>
    </div>

    <div class="bg-slate-50/50 px-8 py-5 border-t border-slate-100 flex items-center justify-between">
      <p class="text-[10px] font-black text-slate-400 uppercase tracking-widest">Database Record Count: {filteredRecords.length}</p>
      <div class="flex space-x-2">
        <button disabled class="px-4 py-2 bg-white border border-slate-200 rounded-xl text-xs font-bold text-slate-400 cursor-not-allowed">Previous Page</button>
        <button disabled class="px-4 py-2 bg-white border border-slate-200 rounded-xl text-xs font-bold text-slate-400 cursor-not-allowed">Next Page</button>
      </div>
    </div>
  </div>
</div>
