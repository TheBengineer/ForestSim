// Distributed-year check for the ne-beta wasm engine, run in Node without the page.
//
// A reference replica runs ne_sim_new / ne_sim_step. A distributed run uses K + 1 replicas
// (K extra), each a separate wasm instance with its own memory. Each year, unit u of the light
// is computed by replica p = u mod (K + 1), the unit sums are added into a combined buffer in
// unit order (the first unit starts the buffer, as the wasm header describes), and the combined
// sums are given to every replica with ne_year_apply. Every frame and summary must match the
// reference byte for byte.
//
// Only the public wasm exports are used. Memory views are copied right after the call that
// produces them, and never kept across another call.

import { readFileSync, writeFileSync } from 'node:fs';

// the release build of ne-beta (cargo build --release --target wasm32-unknown-unknown --lib)
const WASM = new URL('../ne-beta/target/wasm32-unknown-unknown/release/ne_beta.wasm', import.meta.url);
// the report is written only when THREADS_CHECK_OUT names a file (pass a scratch path)
const OUT = process.env.THREADS_CHECK_OUT || null;
const KS = [1, 2, 3, 5];
const CASES = [
  { name: 'forest start 100', pasture: 0, start: 100, years: 6 },
  { name: 'pasture start 0', pasture: 1, start: 0, years: 4 },
];
const SUMMARY_COUNT = 5;

const lines = [];
function say(s) {
  console.log(s);
  lines.push(s);
}

const wasmBytes = readFileSync(WASM);
const wasmModule = await WebAssembly.compile(wasmBytes);

async function newReplica() {
  const inst = await WebAssembly.instantiate(wasmModule, {});
  return inst.exports;
}

// copies, never views: the returned arrays own their bytes
function frameCopy(ex) {
  const n = ex.ne_sim_frame();
  const p = ex.ne_sim_frame_ptr();
  return new Uint8Array(ex.memory.buffer, p, n).slice();
}

function summaryBytes(ex) {
  const vals = new Float64Array(SUMMARY_COUNT);
  for (let i = 0; i < SUMMARY_COUNT; i++) vals[i] = ex.ne_sim_summary(i);
  return new Uint8Array(vals.buffer.slice(0));
}

function sameBytes(a, b) {
  return a.byteLength === b.byteLength && Buffer.from(a.buffer, a.byteOffset, a.byteLength).equals(Buffer.from(b.buffer, b.byteOffset, b.byteLength));
}

function firstDiff(a, b) {
  const n = Math.min(a.byteLength, b.byteLength);
  for (let i = 0; i < n; i++) if (a[i] !== b[i]) return i;
  return a.byteLength === b.byteLength ? -1 : n;
}

// reference: ne_sim_new then ne_sim_step, recording the start and each year
async function runReference(c) {
  const ex = await newReplica();
  ex.ne_sim_new(c.pasture, c.start);
  const y0 = ex.ne_sim_year();
  const total = y0 + c.years;
  const frames = [frameCopy(ex)];
  const sums = [summaryBytes(ex)];
  const t0 = performance.now();
  for (let i = 0; i < c.years; i++) {
    if (ex.ne_sim_step(total) !== 1) throw new Error(`reference: ne_sim_step returned 0 at step ${i + 1}`);
    frames.push(frameCopy(ex));
    sums.push(summaryBytes(ex));
  }
  const secs = (performance.now() - t0) / 1000;
  if (ex.ne_sim_year() !== total) throw new Error(`reference: year ${ex.ne_sim_year()} != ${total}`);
  return { frames, sums, secsPerYear: secs / c.years, y0, total };
}

// distributed: K + 1 replicas, unit u on replica u mod (K + 1), ordered combine, apply everywhere
async function runDistributed(c, K) {
  const R = K + 1;
  const reps = [];
  for (let r = 0; r < R; r++) {
    const ex = await newReplica();
    ex.ne_sim_new(c.pasture, c.start);
    reps.push(ex);
  }
  const y0 = reps[0].ne_sim_year();
  const total = y0 + c.years;
  const frames = [frameCopy(reps[0])];
  const sums = [summaryBytes(reps[0])];
  const replicaMismatch = [];
  let yearSecs = 0;

  for (let i = 0; i < c.years; i++) {
    const t0 = performance.now();

    const n = reps[0].ne_year_begin(total);
    if (n === 0) throw new Error(`distributed K=${K}: ne_year_begin returned 0 at year ${i + 1}`);
    for (let r = 1; r < R; r++) {
      const nr = reps[r].ne_year_begin(total);
      if (nr !== n) throw new Error(`distributed K=${K}: replica ${r} has ${nr} directions, expected ${n}`);
    }
    const L = reps[0].ne_year_len();
    for (let r = 1; r < R; r++) {
      if (reps[r].ne_year_len() !== L) throw new Error(`distributed K=${K}: flat length differs on replica ${r}`);
    }

    // ordered combine: unit u is computed by replica u mod R; the first unit starts the buffer
    let combined = null;
    for (let u = 0; u < n; u++) {
      const ex = reps[u % R];
      const got = ex.ne_year_unit(u);
      if (got !== L) throw new Error(`distributed K=${K}: unit ${u} length ${got} != ${L}`);
      const unit = new Float64Array(ex.memory.buffer, ex.ne_year_unit_ptr(), L).slice();
      if (combined === null) {
        combined = unit;
      } else {
        for (let k = 0; k < L; k++) combined[k] = combined[k] + unit[k];
      }
    }

    // every replica receives the combined sums, then applies the year
    for (let r = 0; r < R; r++) {
      const ex = reps[r];
      new Float64Array(ex.memory.buffer, ex.ne_year_in_ptr(), L).set(combined);
      if (ex.ne_year_apply() !== 1) throw new Error(`distributed K=${K}: ne_year_apply returned 0 on replica ${r}`);
    }
    yearSecs += (performance.now() - t0) / 1000;

    frames.push(frameCopy(reps[0]));
    sums.push(summaryBytes(reps[0]));

    // the other replicas must agree with replica 0 as well
    for (let r = 1; r < R; r++) {
      if (!sameBytes(frameCopy(reps[r]), frames[frames.length - 1]) || !sameBytes(summaryBytes(reps[r]), sums[sums.length - 1])) {
        replicaMismatch.push(`year ${i + 1} replica ${r}`);
      }
    }
  }
  if (reps[0].ne_sim_year() !== total) throw new Error(`distributed K=${K}: year ${reps[0].ne_sim_year()} != ${total}`);
  return { frames, sums, secsPerYear: yearSecs / c.years, replicaMismatch };
}

let allOk = true;
const perK = new Map(KS.map((K) => [K, []]));
const refSecs = [];

say(`ne_beta wasm: ${WASM}`);
say(`module bytes: ${wasmBytes.length}`);
say('');

for (const c of CASES) {
  const ref = await runReference(c);
  refSecs.push(ref.secsPerYear);
  say(`[${c.name}] reference: years ${ref.y0} to ${ref.total}, ${ref.frames.length} frames, ${ref.secsPerYear.toFixed(4)} s per year`);

  for (const K of KS) {
    const d = await runDistributed(c, K);
    perK.get(K).push(d.secsPerYear);
    let ok = true;
    const problems = [];
    if (d.frames.length !== ref.frames.length) {
      ok = false;
      problems.push(`frame count ${d.frames.length} != ${ref.frames.length}`);
    }
    const count = Math.min(d.frames.length, ref.frames.length);
    for (let i = 0; i < count; i++) {
      const yr = ref.y0 + i;
      if (!sameBytes(d.frames[i], ref.frames[i])) {
        ok = false;
        problems.push(`year ${yr}: frame differs (lengths ${d.frames[i].byteLength} vs ${ref.frames[i].byteLength}, first diff at byte ${firstDiff(d.frames[i], ref.frames[i])})`);
      }
      if (!sameBytes(d.sums[i], ref.sums[i])) {
        ok = false;
        problems.push(`year ${yr}: summary differs`);
      }
    }
    for (const m of d.replicaMismatch) {
      ok = false;
      problems.push(`${m}: replica differs from replica 0`);
    }
    if (!ok) allOk = false;
    say(`  K=${K} (${K + 1} replicas): ${ok ? 'byte identical' : 'MISMATCH'}, ${d.secsPerYear.toFixed(4)} s per year`);
    for (const p of problems) say(`    ${p}`);
  }
  say('');
}

say('seconds per year, averaged over both starts:');
const refAvg = refSecs.reduce((a, b) => a + b, 0) / refSecs.length;
say(`  reference (1 replica, ne_sim_step): ${refAvg.toFixed(4)}`);
for (const K of KS) {
  const v = perK.get(K);
  const avg = v.reduce((a, b) => a + b, 0) / v.length;
  say(`  K=${K} (${K + 1} replicas): ${avg.toFixed(4)}`);
}
say('');
say(allOk ? 'RESULT: ok (every K matched the reference byte for byte on both starts)' : 'RESULT: FAILED (see mismatches above)');

if (OUT) writeFileSync(OUT, lines.join('\n') + '\n');
process.exitCode = allOk ? 0 : 1;
