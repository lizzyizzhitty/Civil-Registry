<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { page } from '$app/state';
  import { ChevronLeft, Save, User, MapPin, Calendar, Heart, ClipboardCheck, Info } from 'lucide-svelte';
  import { goto } from '$app/navigation';

  const bookId = page.url.searchParams.get('bookId');

  let record = {
    id: '',
    book_id: bookId || '',
    certificate_number: '',
    registry_number: '',
    date_of_registration: new Date().toISOString().split('T')[0],

    // Child Info
    child_first_name: '',
    child_middle_name: '',
    child_last_name: '',
    child_suffix: '',
    sex: 'MALE',
    date_of_birth: '',
    time_of_birth: '',
    place_of_birth_hospital: '',
    place_of_birth_barangay: '',
    place_of_birth_city: '',
    place_of_birth_province: '',
    type_of_birth: 'Single',
    birth_order: '1st',

    // Mother Info
    mother_first_name: '',
    mother_middle_name: '',
    mother_last_name: '',
    mother_age: null as number | null,
    mother_citizenship: 'Filipino',
    mother_occupation: '',
    mother_residence: '',

    // Father Info
    father_first_name: '',
    father_middle_name: '',
    father_last_name: '',
    father_age: null as number | null,
    father_citizenship: 'Filipino',
    father_occupation: '',
    father_residence: '',

    // Marriage/Legitimacy
    parent_marriage_date: '',
    parent_marriage_place: '',
    legitimacy_status: 'Legitimate',

    // Attendant
    attendant_name: '',
    attendant_title: '',
    attendant_address: '',

    remarks: '',
    created_at: ''
  };

  let loading = false;
  let error = '';

  async function handleSave() {
    if (!bookId) {
      error = 'No book associated with this record';
      return;
    }

    loading = true;
    error = '';
    try {
      await invoke('create_birth_record', { record });
      goto(`/books/${bookId}`);
    } catch (e) {
      error = String(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    if (!bookId) {
      alert("Error: No Registry Book ID provided.");
      goto('/dashboard');
    }
  });
</script>

<div class="max-w-5xl mx-auto space-y-8">
  <!-- Header -->
  <div class="flex items-center justify-between">
    <div class="flex items-center space-x-4">
      <button
        on:click={() => window.history.back()}
        class="p-2 hover:bg-slate-200 rounded-full transition-colors text-slate-600"
      >
        <ChevronLeft size={20} />
      </button>
      <div>
        <h1 class="text-2xl font-bold text-slate-800">New Birth Record (Form 1A)</h1>
        <p class="text-slate-500 text-sm">Registering to Registry Book: <span class="font-mono text-xs">{bookId}</span></p>
      </div>
    </div>

    <button
      on:click={handleSave}
      disabled={loading}
      class="bg-blue-700 hover:bg-blue-800 text-white font-bold py-2.5 px-6 rounded-lg flex items-center space-x-2 transition-all shadow-sm disabled:opacity-50"
    >
      <Save size={20} />
      <span>{loading ? 'Saving...' : 'Save Record'}</span>
    </button>
  </div>

  {#if error}
    <div class="bg-red-50 border border-red-200 text-red-700 px-4 py-3 rounded-lg text-sm flex items-center space-x-2">
      <Info size={16} />
      <span>{error}</span>
    </div>
  {/if}

  <form class="space-y-8 pb-20">
    <!-- Child's Information -->
    <section class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
      <div class="bg-slate-50 px-6 py-3 border-b border-slate-200 flex items-center space-x-2">
        <User size={16} class="text-blue-700" />
        <h2 class="text-xs font-bold text-slate-700 uppercase tracking-wider">1. Child's Information</h2>
      </div>
      <div class="p-6 grid grid-cols-1 md:grid-cols-4 gap-6">
        <div>
          <label for="child_first" class="form-label">First Name</label>
          <input id="child_first" type="text" bind:value={record.child_first_name} class="form-input" required />
        </div>
        <div>
          <label for="child_mid" class="form-label">Middle Name</label>
          <input id="child_mid" type="text" bind:value={record.child_middle_name} class="form-input" />
        </div>
        <div>
          <label for="child_last" class="form-label">Last Name</label>
          <input id="child_last" type="text" bind:value={record.child_last_name} class="form-input" required />
        </div>
        <div>
          <label for="child_suffix" class="form-label">Suffix (e.g. Jr.)</label>
          <input id="child_suffix" type="text" bind:value={record.child_suffix} class="form-input" />
        </div>

        <div>
          <label for="sex" class="form-label">Sex</label>
          <select id="sex" bind:value={record.sex} class="form-input">
            <option value="MALE">MALE</option>
            <option value="FEMALE">FEMALE</option>
          </select>
        </div>
        <div>
          <label for="dob" class="form-label">Date of Birth</label>
          <input id="dob" type="date" bind:value={record.date_of_birth} class="form-input" required />
        </div>
        <div>
          <label for="tob" class="form-label">Time of Birth</label>
          <input id="tob" type="time" bind:value={record.time_of_birth} class="form-input" />
        </div>
        <div>
          <label for="birth_type" class="form-label">Type of Birth</label>
          <select id="birth_type" bind:value={record.type_of_birth} class="form-input">
            <option value="Single">Single</option>
            <option value="Twin">Twin</option>
            <option value="Triplet">Triplet</option>
          </select>
        </div>

        <div class="md:col-span-2">
          <label for="pob_hospital" class="form-label">Hospital/Clinic/Institution</label>
          <input id="pob_hospital" type="text" bind:value={record.place_of_birth_hospital} class="form-input" placeholder="Name of Hospital" />
        </div>
        <div>
          <label for="pob_brgy" class="form-label">Barangay</label>
          <input id="pob_brgy" type="text" bind:value={record.place_of_birth_barangay} class="form-input" />
        </div>
        <div>
          <label for="birth_order" class="form-label">Birth Order</label>
          <input id="birth_order" type="text" bind:value={record.birth_order} class="form-input" placeholder="e.g. 1st, 2nd" />
        </div>

        <div class="md:col-span-2">
          <label for="pob_city" class="form-label">City / Municipality</label>
          <input id="pob_city" type="text" bind:value={record.place_of_birth_city} class="form-input" required />
        </div>
        <div class="md:col-span-2">
          <label for="pob_province" class="form-label">Province</label>
          <input id="pob_province" type="text" bind:value={record.place_of_birth_province} class="form-input" required />
        </div>
      </div>
    </section>

    <!-- Mother's Details -->
    <section class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
      <div class="bg-slate-50 px-6 py-3 border-b border-slate-200 flex items-center space-x-2">
        <User size={16} class="text-pink-600" />
        <h2 class="text-xs font-bold text-slate-700 uppercase tracking-wider">2. Mother's Details</h2>
      </div>
      <div class="p-6 grid grid-cols-1 md:grid-cols-4 gap-6">
        <div>
          <label for="mother_first" class="form-label">First Name</label>
          <input id="mother_first" type="text" bind:value={record.mother_first_name} class="form-input" required />
        </div>
        <div>
          <label for="mother_mid" class="form-label">Middle Name</label>
          <input id="mother_mid" type="text" bind:value={record.mother_middle_name} class="form-input" />
        </div>
        <div>
          <label for="mother_last" class="form-label">Last Name (Maiden)</label>
          <input id="mother_last" type="text" bind:value={record.mother_last_name} class="form-input" required />
        </div>
        <div>
          <label for="mother_age" class="form-label">Age at birth</label>
          <input id="mother_age" type="number" bind:value={record.mother_age} class="form-input" />
        </div>

        <div>
          <label for="mother_citizen" class="form-label">Citizenship</label>
          <input id="mother_citizen" type="text" bind:value={record.mother_citizenship} class="form-input" />
        </div>
        <div class="md:col-span-3">
          <label for="mother_occ" class="form-label">Occupation</label>
          <input id="mother_occ" type="text" bind:value={record.mother_occupation} class="form-input" />
        </div>
        <div class="md:col-span-4">
          <label for="mother_res" class="form-label">Residence (Street, Barangay, City/Mun, Province)</label>
          <input id="mother_res" type="text" bind:value={record.mother_residence} class="form-input" />
        </div>
      </div>
    </section>

    <!-- Father's Details -->
    <section class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
      <div class="bg-slate-50 px-6 py-3 border-b border-slate-200 flex items-center space-x-2">
        <User size={16} class="text-blue-600" />
        <h2 class="text-xs font-bold text-slate-700 uppercase tracking-wider">3. Father's Details</h2>
      </div>
      <div class="p-6 grid grid-cols-1 md:grid-cols-4 gap-6">
        <div>
          <label for="father_first" class="form-label">First Name</label>
          <input id="father_first" type="text" bind:value={record.father_first_name} class="form-input" />
        </div>
        <div>
          <label for="father_mid" class="form-label">Middle Name</label>
          <input id="father_mid" type="text" bind:value={record.father_middle_name} class="form-input" />
        </div>
        <div>
          <label for="father_last" class="form-label">Last Name</label>
          <input id="father_last" type="text" bind:value={record.father_last_name} class="form-input" />
        </div>
        <div>
          <label for="father_age" class="form-label">Age at birth</label>
          <input id="father_age" type="number" bind:value={record.father_age} class="form-input" />
        </div>

        <div>
          <label for="father_citizen" class="form-label">Citizenship</label>
          <input id="father_citizen" type="text" bind:value={record.father_citizenship} class="form-input" />
        </div>
        <div class="md:col-span-3">
          <label for="father_occ" class="form-label">Occupation</label>
          <input id="father_occ" type="text" bind:value={record.father_occupation} class="form-input" />
        </div>
        <div class="md:col-span-4">
          <label for="father_res" class="form-label">Residence</label>
          <input id="father_res" type="text" bind:value={record.father_residence} class="form-input" />
        </div>
      </div>
    </section>

    <!-- Marriage & Legitimacy -->
    <section class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
      <div class="bg-slate-50 px-6 py-3 border-b border-slate-200 flex items-center space-x-2">
        <Heart size={16} class="text-red-500" />
        <h2 class="text-xs font-bold text-slate-700 uppercase tracking-wider">4. Marriage & Legitimacy</h2>
      </div>
      <div class="p-6 grid grid-cols-1 md:grid-cols-3 gap-6">
        <div>
          <label for="marriage_date" class="form-label">Date of Marriage of Parents</label>
          <input id="marriage_date" type="text" bind:value={record.parent_marriage_date} placeholder="e.g. June 15, 2010" class="form-input" />
        </div>
        <div class="md:col-span-2">
          <label for="marriage_place" class="form-label">Place of Marriage</label>
          <input id="marriage_place" type="text" bind:value={record.parent_marriage_place} class="form-input" />
        </div>
        <div>
          <label for="legitimacy" class="form-label">Legitimacy Status</label>
          <select id="legitimacy" bind:value={record.legitimacy_status} class="form-input">
            <option value="Legitimate">Legitimate</option>
            <option value="Illegitimate">Illegitimate</option>
            <option value="Acknowledged">Acknowledged by Father</option>
          </select>
        </div>
      </div>
    </section>

    <!-- Attendant & Registry -->
    <section class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
      <div class="bg-slate-50 px-6 py-3 border-b border-slate-200 flex items-center space-x-2">
        <ClipboardCheck size={16} class="text-green-600" />
        <h2 class="text-xs font-bold text-slate-700 uppercase tracking-wider">5. Attendant & Registry Details</h2>
      </div>
      <div class="p-6 grid grid-cols-1 md:grid-cols-3 gap-6">
        <div>
          <label for="att_name" class="form-label">Attendant Name</label>
          <input id="att_name" type="text" bind:value={record.attendant_name} class="form-input" />
        </div>
        <div>
          <label for="att_title" class="form-label">Title/Position</label>
          <input id="att_title" type="text" bind:value={record.attendant_title} placeholder="e.g. Physician, Midwife" class="form-input" />
        </div>
        <div>
          <label for="att_addr" class="form-label">Attendant Address</label>
          <input id="att_addr" type="text" bind:value={record.attendant_address} class="form-input" />
        </div>

        <div>
          <label for="reg_num" class="form-label">Registry Number</label>
          <input id="reg_num" type="text" bind:value={record.registry_number} class="form-input" />
        </div>
        <div>
          <label for="reg_date" class="form-label">Date of Registration</label>
          <input id="reg_date" type="date" bind:value={record.date_of_registration} class="form-input" />
        </div>
        <div>
          <label for="remarks" class="form-label">Remarks / Annotations</label>
          <textarea id="remarks" bind:value={record.remarks} class="form-input h-10"></textarea>
        </div>
      </div>
    </section>
  </form>
</div>

<style>
  .form-label {
    @apply block text-xs font-bold text-slate-500 uppercase mb-1.5;
  }
  .form-input {
    @apply w-full px-4 py-2 bg-slate-50 border border-slate-200 rounded-lg focus:ring-2 focus:ring-blue-500 focus:bg-white outline-none transition-all text-sm;
  }
</style>
