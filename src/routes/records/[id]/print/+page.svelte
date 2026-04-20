<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { page } from '$app/state';
  import { Printer, ChevronLeft, Download, ShieldCheck } from 'lucide-svelte';

  const recordId = page.params.id;
  let record: any = null;
  let loading = true;

  async function fetchRecord() {
    try {
      record = await invoke('get_birth_record', { id: recordId });
    } catch (e) {
      console.error(e);
    } finally {
      loading = false;
    }
  }

  function handlePrint() {
    window.print();
  }

  function formatDate(d: string | null) {
    if (!d) return '---';
    try {
      return new Date(d).toLocaleDateString('en-US', { month: 'long', day: 'numeric', year: 'numeric' });
    } catch {
      return d;
    }
  }

  onMount(fetchRecord);
</script>

<div class="space-y-6 no-print">
  <div class="flex items-center justify-between">
    <div class="flex items-center space-x-4">
      <button
        on:click={() => window.history.back()}
        class="p-2 hover:bg-slate-200 rounded-full transition-colors text-slate-600"
      >
        <ChevronLeft size={20} />
      </button>
      <div>
        <h1 class="text-2xl font-bold text-slate-800">Certificate Print Preview</h1>
        <p class="text-sm text-slate-500">Official Form 1A Layout (Birth Available)</p>
      </div>
    </div>

    <div class="flex space-x-3">
       <button
        on:click={handlePrint}
        class="bg-blue-700 hover:bg-blue-800 text-white font-bold py-2.5 px-6 rounded-lg flex items-center space-x-2 transition-all shadow-sm"
      >
        <Printer size={20} />
        <span>Print Now</span>
      </button>
    </div>
  </div>
</div>

{#if loading}
  <div class="flex items-center justify-center py-20 no-print">
    <p class="text-slate-400 animate-pulse font-bold tracking-widest uppercase text-xs">Generating Document...</p>
  </div>
{:else if !record}
  <div class="bg-white border border-slate-200 rounded-xl p-12 text-center no-print">
    <p class="text-slate-400 font-medium">Record not found. It may have been deleted.</p>
  </div>
{:else}
  <!-- Official Form 1A Layout -->
  <div class="print-container bg-white mx-auto shadow-2xl mt-8 mb-20">
    <div class="p-16 text-slate-900 font-serif relative">
      <!-- Watermark Simulation -->
      <div class="absolute inset-0 flex items-center justify-center pointer-events-none opacity-[0.03]">
         <ShieldCheck size={500} />
      </div>

      <div class="text-center space-y-1 mb-12">
        <h2 class="text-lg italic font-normal">Civil Registry Form No. 1A (Birth-available)</h2>
        <div class="pt-8 space-y-0.5">
          <p class="font-bold text-sm">Republic of the Philippines</p>
          <p class="font-bold uppercase tracking-[0.2em] text-xl">OFFICE OF THE CIVIL REGISTRAR</p>
          <p class="font-bold text-sm">{record.place_of_birth_city}, {record.place_of_birth_province}</p>
        </div>
      </div>

      <div class="flex justify-end mt-12 mb-20">
        <div class="border-b border-black px-10">
           <span class="text-sm">{formatDate(new Date().toISOString())}</span>
        </div>
      </div>

      <div class="space-y-10 leading-relaxed text-[15px]">
        <p class="font-bold uppercase tracking-tight">TO WHOM IT MAY CONCERN:</p>

        <p class="text-justify indent-12">
          We certify that, among others, the following facts of birth appear in our Register of Births on page <span class="border-b border-black px-8">---</span> of book number <span class="border-b border-black px-8 font-bold">{record.certificate_number.split('-')[2]?.slice(0,4) || '---'}</span>.
        </p>

        <div class="grid grid-cols-[240px_1fr] gap-y-2.5 mt-12">
          <div class="font-bold uppercase text-xs tracking-wider">Registry number</div>
          <div class="border-b border-black px-2 font-mono font-bold text-blue-900">{record.registry_number || '---'}</div>

          <div class="font-bold uppercase text-xs tracking-wider">Date of registration</div>
          <div class="border-b border-black px-2">{formatDate(record.date_of_registration)}</div>

          <div class="font-bold uppercase text-xs tracking-wider">Name of child</div>
          <div class="border-b border-black px-2 font-bold text-lg uppercase tracking-tight">
            {record.child_first_name} {record.child_middle_name || ''} {record.child_last_name} {record.child_suffix || ''}
          </div>

          <div class="font-bold uppercase text-xs tracking-wider">Sex</div>
          <div class="border-b border-black px-2 uppercase">{record.sex}</div>

          <div class="font-bold uppercase text-xs tracking-wider">Date of birth</div>
          <div class="border-b border-black px-2 font-bold">{formatDate(record.date_of_birth)} {record.time_of_birth ? `@ ${record.time_of_birth}` : ''}</div>

          <div class="font-bold uppercase text-xs tracking-wider">Place of birth</div>
          <div class="border-b border-black px-2 text-sm">
            {[record.place_of_birth_hospital, record.place_of_birth_barangay, record.place_of_birth_city, record.place_of_birth_province].filter(Boolean).join(', ')}
          </div>

          <div class="font-bold uppercase text-xs tracking-wider">Name of mother</div>
          <div class="border-b border-black px-2 uppercase font-medium">{record.mother_first_name} {record.mother_middle_name || ''} {record.mother_last_name}</div>

          <div class="font-bold uppercase text-xs tracking-wider">Citizenship of mother</div>
          <div class="border-b border-black px-2">{record.mother_citizenship}</div>

          <div class="font-bold uppercase text-xs tracking-wider">Name of father</div>
          <div class="border-b border-black px-2 uppercase font-medium">{record.father_first_name || '---'} {record.father_middle_name || ''} {record.father_last_name || ''}</div>

          <div class="font-bold uppercase text-xs tracking-wider">Citizenship of father</div>
          <div class="border-b border-black px-2">{record.father_citizenship || '---'}</div>

          <div class="font-bold uppercase text-xs tracking-wider">Date of marriage of parents</div>
          <div class="border-b border-black px-2">{record.parent_marriage_date || '---'}</div>

          <div class="font-bold uppercase text-xs tracking-wider">Place of marriage of parents</div>
          <div class="border-b border-black px-2">{record.parent_marriage_place || '---'}</div>
        </div>

        <p class="mt-12 text-justify">
          This certification is issued to <span class="border-b border-black px-12">---</span> upon his/her request.
        </p>
      </div>

      <div class="mt-28 ml-auto w-fit text-center space-y-1">
        <p class="font-bold uppercase border-b border-black px-8 min-w-[280px]">---</p>
        <p class="text-[10px] font-bold uppercase tracking-widest">Name and Signature of Civil Registrar</p>
        <p class="text-[10px] font-medium uppercase">Designation</p>
      </div>

      <div class="mt-16 space-y-1">
        <p class="font-bold uppercase text-[10px] tracking-widest">Verified by:</p>
        <div class="pt-10 text-center w-fit mx-auto">
          <p class="font-bold border-b border-black px-12 min-w-[240px]">---</p>
          <p class="text-[10px] font-bold uppercase tracking-widest">Name and Signature</p>
          <p class="text-[10px] font-medium uppercase">Position</p>
        </div>
      </div>

      <div class="mt-24 space-y-1.5 text-xs">
        <p><span class="font-bold w-32 inline-block uppercase tracking-tighter">Amount Paid:</span> <span class="border-b border-black px-16">---</span></p>
        <p><span class="font-bold w-32 inline-block uppercase tracking-tighter">O.R. Number:</span> <span class="border-b border-black px-16">---</span></p>
        <p><span class="font-bold w-32 inline-block uppercase tracking-tighter">Date Paid:</span> <span class="border-b border-black px-16">---</span></p>
      </div>

      <div class="mt-16 pt-8 border-t border-slate-200">
         <p class="text-[10px] leading-relaxed text-slate-600">
            <strong>Note:</strong> A mark, erasure or alteration of any entry invalidates this certification. This is a system-generated document from the Civil Registry PH (Offline Edition).
         </p>
      </div>

      <div class="absolute bottom-10 right-10 text-[10px] font-mono text-slate-400">
        REF: {record.certificate_number} / P: 50
      </div>
    </div>
  </div>
{/if}

<style>
  .print-container {
    width: 8.5in;
    min-height: 11in;
    background: white;
  }

  @media print {
    :global(body) {
      background: white !important;
      padding: 0 !important;
      margin: 0 !important;
    }

    .no-print {
      display: none !important;
    }

    .print-container {
      box-shadow: none !important;
      margin: 0 !important;
      width: 100% !important;
    }

    .app-container {
        display: block !important;
        background: white !important;
    }

    :global(aside), :global(header) {
        display: none !important;
    }

    :global(main) {
        padding: 0 !important;
        margin: 0 !important;
    }
  }
</style>
