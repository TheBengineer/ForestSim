# Cheaper light for the summer pass: approximations and tests (Opus research note)

Scope: per-year light cost at about 250 directions (200 stratified sun, 46 sky, 2 spring). Acceptance is SPEC_BETA §12 item 7:
- per-crown median error ≤ 2%, 95th percentile ≤ 10%
- NPP sign wrong for ≤ 1% of trees
- stand total within 1%
- sparse-cell RMSE ≤ 5%
- 10-year bias ≤ 1%

No code was written. Speed-ups are order-of-magnitude estimates. Claims about literature or hardware that I could not check here are marked *(unverified)*.

## 0. Baseline, and what the existing reference can test
- **Baseline cost.** The engine design is parallel rays on a grid with per-crown entry and exit.
  - Per-crown attribution for year-10 saplings (crown radius about 0.3–0.7 m) needs a ray spacing of about 0.25 m.
  - On a 64 m block that is about 65,000 rays per direction, or about 16 M rays a year at 250 directions.
  - Rust BVH traversal of simple ellipsoids runs at roughly 10–30 M rays per second per core *(unverified)*.
  - That gives about 0.5–1.5 s per stand-year on one core, already at or above the 0.5 s target.
- **Where the cost goes.**
  - Traversal (finding which crowns a ray crosses) dominates. The chord arithmetic is closed-form and cheap.
  - Cost grows with stem count, so year 10 (about 10,000 stems) is the worst year.
- **What `out/raycount/matrices.npz` can test.**
  - It holds floor transmission only: TS is 1,246 sun directions × 3,600 cells and TV is 512 sky directions × 3,600 cells.
  - The scene has one uniform K per crown, no layers and 160 crowns.
  - It cannot test any per-crown criterion or the NPP-sign criterion.
- **First prerequisite for every test below.** Regenerate the `raycount.py` scene (seed 3) and add a per-crown reference:
  - a matrix of absorbed light per crown per direction, for the same 1,246 and 512 directions
  - a scene variant with 3×4 layer cells
  - a dense year-10 variant (about 2,000 small crowns on 60 × 60 m)

  Without these, only the floor criteria can be checked.

Each candidate below is one of two kinds:
- **Exact** methods give the same numbers as the reference and only need timing.
- **Approximate** methods need the error tests.

## 1. Rasterised ID buffer with screen-door transparency: reject the stochastic mask, adopt an exact orthographic fragment buffer
- **Stochastic mask.** Each pixel of crown j is kept as opaque with probability 1 − e^(−k·chord(pixel)). Masks must be independent across crowns and pixels.
  - Under those conditions the expected transmitted light is Π T_j.
  - The expected absorption by crown j is Π_{i before j} T_i · (1 − T_j).
  - So the mask gives Beer–Lambert in expectation. Two crowns in line come out correctly only if their masks are independent. A fixed pattern such as a checkerboard correlates them: two crowns give max(T) instead of the product, which is wrong.
- **Variance.** Each pixel is a Bernoulli draw, so a crown covering n pixels has relative error of about √((1−p)/(p·n)).
  - A sapling covering 10–30 pixels at p ≈ 0.5 has about 20–30% error per pass.
  - Getting under 2% median needs about 100 or more repeats, which gives back all the savings.
- **Seedlings.** Crowns smaller than a pixel alias to 0 or 1 pixel unless coverage is fractional.
- **Better: an exact orthographic fragment buffer (A-buffer)** for each direction:
  1. Rasterise each crown's projected ellipse, or the cone's projected outline, onto a grid perpendicular to the ray direction, at about 0.15–0.25 m.
  2. Store per pixel (crown, t_in, t_out, k).
  3. Sort the events per pixel and apply Beer–Lambert segment by segment.
  - In intervals where crowns overlap, share absorption in proportion k_j / Σk. This also fixes a bias in SPEC §12 item 2, where processing whole crowns in sequence over-credits the first crown in an overlap.
- **Cost.** Proportional to total projected crown area in pixels × depth complexity (about 3–8), with no BVH.
  - Estimated 3–10× faster than BVH rays *(unverified)*. Exact to the pixel size.
- **Breaks nothing.** Energy closes per pixel.
  - Shadow resolution equals the pixel size. Use fractional edge coverage, or analytic area per pixel, for small crowns.
  - The torus is handled by wrapping pixel coordinates.
- **Floor light alone is order-independent:** T = Π T_j, so it can use plain multiplicative blending on a GPU later.
- **Test (exact, timing only).** On the raycount scene, rasterise 50 TS directions and compare with the TS rows. Expect agreement within the pixel-edge error (< 0.5% sparse RMSE). Then time it against the BVH at 160 and 2,000 crowns.

## 2. Voxel light-propagation grid: approximate, promising
- **Grid.** One leaf-area grid per year, shared by all directions.
  - A 64 × 64 × 32 m block at 0.5 m is 128 × 128 × 64 ≈ 1.05 M voxels.
  - Storage: Σk per voxel in f32 is 4 MB. A sparse owner list (crown id and k share, typically 1–3 per voxel) adds about 10–20 MB.
  - At 0.25 m the grid is 8.4 M voxels, about 100 MB, and costs 8× more.
- **Propagation per direction.** Shear-warp: shift each layer by Δz·tanθ with bilinear resampling (Lacroute & Levoy 1994, used for volume rendering). Alternatively, run a 2D grid of 3D-DDA rays.
  - Each voxel passes on light_out = light_in · e^(−Σk·ℓ). It absorbs (light_in − light_out), split by k_j/Σk among the owners.
  - Cost is about 1 M voxel operations per direction, or about 0.26 G per year at 250 directions: roughly 0.1–0.3 s per stand-year on one core *(unverified)*.
  - The cost does not depend on stem count. That is the main win at year 10.
- **Error.**
  - Voxelising blurs crown edges by about one voxel.
  - With fractional occupancy (sub-sample 4³ points per voxel, or analytic volume), leaf area is conserved, so stand totals are almost exact.
  - Per-crown error grows with voxel size / crown radius. My estimate is a few percent for crowns of radius ≥ 2 m at 0.5 m voxels, and 10–30% for saplings of radius ≤ 0.5 m *(estimate, to test)*.
  - Bilinear shear resampling adds numerical diffusion, which softens sunfleck edges. That is the main risk to the sparse-cell criterion.
- **Relation to the §12 item 2 layers.** The 3 shells × 4 slices are crown-relative; voxels are world-fixed.
  - Map them by giving each voxel the cell id of its owner crown, so per-cell absorption and leaf economics still work.
  - A voxel that straddles shell boundaries takes the fractional mix.
- **What else it affects.**
  - Energy closes exactly if the resampling weights sum to 1.
  - The torus wraps for free in the shear.
  - Seedlings read the propagated light at the floor layer. Their own shading is negligible.
- **Test.**
  - Floor: on the raycount scene at 0.5 and 0.25 m voxels, compare floor light with TS and TV.
  - Per crown: compare absorbed light per crown with the new per-crown reference.
  - Report the per-crown error split by crown radius, to find where the voxel size fails.

## 3. Hybrid: voxel canopy plus rays for floor cells or small crowns
- **Rule.** Crowns of radius ≥ 4 voxel widths go through the voxel grid. Small crowns and floor cells are handled separately:
  - (a) A small crown reads the propagated light field at its own voxel layer, which costs O(1) per crown per direction. It absorbs that light × (1 − e^(−τ_own)) using its own analytic chord. Its leaf area still enters the grid, so it still shades others.
  - (b) Tracing true rays from each small crown through the grid by DDA costs about 10,000 crowns × 8 rays × 60 steps × 250 directions ≈ 1.2 G steps a year. That is too expensive, so use (a).
- **Cost.** About the voxel cost, plus O(number of crowns) per direction.
- **Error.** Small crowns see light blurred to the voxel scale, which is acceptable because they are about that size.
- **Breaks.** Shading between small crowns inside the same voxel is mixed rather than resolved.
- **Test.** As in §2, on the dense year-10 variant, with and without rule (a).

## 4. Packet and frustum tracing: exact, moderate gain
- **Method.** All rays in one direction are parallel, so they are fully coherent.
  - Trace 8 × 8 floor-ray tiles as a packet, or as a frustum against the BVH, with SIMD intersection.
  - Wald et al. (2001) and later coherent ray-tracing work report 2–4× for packets and more for frusta *(unverified for this scene)*.
- **Error and side effects.** None.
- **Combined with §1.** Partly redundant: rasterisation already reaches maximum coherence.
- **Test.** Timing only, on the raycount scene, against the scalar BVH.

## 5. Crown transmittance tables: small gain as stated
- **Why little gain.** An ellipsoid or cone chord with uniform k is closed-form, so a table saves no arithmetic. The cost is traversal, and a table does not remove it.
- **Useful variant: optical-depth footprint splatting for floor light.** Per direction, add each crown's projected optical-depth footprint τ_j(x − x_j) onto the floor grid. Footprints come from a per-shape, per-direction table, or are computed analytically.
  - Floor transmission = exp(−Σ τ_j). Order does not matter, so floor light is exact up to the footprint grid.
  - Cost = Σ footprint cells, about 0.1 M per direction at both year 10 and year 100.
  - It does not give per-crown attribution. Approximating T_above with "crowns whose centre is higher" is wrong for interlocking crowns.
- **Test.** Floor only, against TS: exact up to the grid. Time it.

## 6. Temporal reuse: approximate, with a lag risk
- **Exact reuse fails:** every crown grows every year, so nothing is unchanged.
- **Workable form: temporal accumulation**, as in temporal anti-aliasing in rendering.
  - Each year traces a rotating subset of strata (for example 50 of 200 sun and 12 of 46 sky).
  - Per-crown light is a running mean over the last 4 years, rescaled by each year's stand geometry.
  - Cost: about 4× less.
- **Risk: lag.** When a neighbour dies, the released crown's light updates over about 4 years. On top of the 1-year preformed-bud lag this distorts release responses and the NPP sign.
- **Mitigation: disocclusion reset.** Invalidate the history of crowns inside a dead crown's shadow footprint over the sun band, and re-sample them in full.
- **Test.** On the matrices, simulate a 10-year sequence by removing one crown at year 5 and adding rows for the changed scene. Compare the accumulated light with the per-year reference. Report the 10-year bias and the release lag.

## 7. Variance reduction
- **Randomised quasi-Monte Carlo.**
  - Use a scrambled Sobol or rank-1 lattice in (day, hour) space instead of 1D time-stratified draws. Owen scrambling keeps the estimate unbiased; Owen 1997 is the standard reference.
  - Shadows make the integrand discontinuous, so expect a modest gain, about 1.3–2× fewer directions for the same error *(estimate)*.
  - Apply the same idea to the sky: randomly rotated spherical Fibonacci points.
- **Control variate.**
  - Build a cheap per-cell or per-crown estimate T_cv(d) = exp(−k·G·LA_path(d)). LA_path is the leaf area along a slanted column, read from a 2D leaf-area splat sheared by direction. It is cheap for all 1,246 directions.
  - Estimator: ∫ w·T_cv (computed exactly) + Σ_n w_n (T − T_cv)(d_n).
  - The gain depends on the correlation between T and T_cv across directions. It is high at high sun and lower at low sun. Expect about 2× *(estimate)*.
  - It stays unbiased, and energy closure holds on average but not in each year. Clip negative estimates to zero.
- **Test (runs on the existing matrices).**
  - For n ∈ {32, 64, 128, 200}, compare stratified, scrambled-Sobol (day × hour) and stratified + control variate.
  - Build T_cv from the scene's crown list (regenerated from seed 3).
  - Use 30 replicates. Report all-cell and sparse-cell RMSE and the 10-year mean bias.

## 8. Other candidates
- **Unified angular quadrature for sun and sky.**
  - Bin the annual leaf-on sun band in (altitude, azimuth), about 60–100 bins, each with its energy weight from the full path. Place one jittered direction per bin, rotated each year.
  - Sky directions that fall inside the sun band reuse those transmissions. Only the off-band sky directions, about 25–30, are traced separately.
  - May and August paths nearly coincide (similar declination), so binning by position on the sky rather than by time removes repeated directions.
  - Expected: about 120 directions instead of 250, about 2×.
  - Changing the diffuse share (searched in tuning, 0.1–0.5) is then a reweighting of the same directions, not a separate pass.
  - Risk: a fixed grid gave 5.9% at 256 in §11. That error came from aliasing, which per-year jitter within bins removes.
  - Test: directly on TS and TV, by binning the 1,246 sun rows by (altitude, azimuth) and drawing one per bin.
- **Adaptive per-cell or per-crown sampling.** Spend more directions only on sparse-light cells and on crowns near compensation.
  - This only helps per-ray methods (§4); a voxel grid or raster pass covers all cells at once.
  - Gain is modest in a closed canopy, where most cells are sparse.
  - Test: on TS, an oracle-allocated sample count by cell class.
- **Hierarchical acceleration.** A two-level BVH (block → crown) rebuilt or refitted each year (refitting, not rebuilding, because crowns move little) cuts build cost, not traversal. It is minor next to §1 and §2.
- **Discrete-ordinates warning.** Any fixed direction set gives "ray effects" (streaks) in the light field. Rotating the set each year, already in the spec for the sky, is the standard remedy, and it averages out over years.

## Ranking (expected speed-up at acceptable error)

| Rank | Method | Kind | Expected speed-up | Main risk |
|---|---|---|---|---|
| 1 | Voxel propagation with small crowns reading the field (§2 + §3a) | Approximate | 5–20× at year 10, 2–5× at year 100 | Per-crown error for crowns under about 4 voxels; shear diffusion at sunfleck edges |
| 2 | Orthographic A-buffer rasterisation (§1) | Exact | 3–10× | Pixel size for saplings; memory for fragment lists |
| 3 | Unified sun-band and sky quadrature (§8) | Approximate | About 2× | Per-year error at about 120 directions |
| 4 | Randomised QMC + control variate (§7) | Approximate, unbiased | 1.5–3× fewer directions | Weak correlation at low sun |
| 5 | Temporal accumulation with disocclusion reset (§6) | Approximate | About 4× | Release lag and NPP sign |
| 6 | Packet or frustum tracing (§4) | Exact | 2–4× | None (engineering only) |
| 7 | Optical-depth splatting (§5) | Exact for floor only | Large for floor | No per-crown attribution |
| — | Stochastic screen door (§1) | Reject | — | Variance; correlated masks |
| — | Crown transmittance tables (§5) | Little gain | — | Traversal, not arithmetic, is the cost |

**Multiplying the gains.** Geometry methods (1, 2, 6) cut the cost of each direction. Direction methods (3, 4, 5) cut the number of directions. One of each can be combined: for example voxel × unified quadrature for about 10–40×.

## Test first
1. **Unified sun-band quadrature with scrambled-Sobol jitter, plus the control variate (§8 + §7).**
   - It runs now on `matrices.npz` (floor criteria) with the scene regenerated from seed 3, and needs no engine work.
   - It decides how many directions any geometry method must handle.
2. **Voxel propagation at 0.5 m and 0.25 m (§2 + §3a)** on the raycount scene and its dense year-10 variant, against the per-crown reference described in §0.
   - This is the largest possible speed-up, and the per-crown error split by crown radius decides it.
   - If it fails for small crowns, fall back to the exact A-buffer (§1), which needs only a timing test.

**Prerequisite for both:** the per-crown absorbed reference and the dense year-10 scene from §0. Without them, no approximation can be accepted against the per-crown and NPP-sign criteria.

## GPU: is it worth moving the light calculation?

**Assumptions.**
- One-acre block, about 250 directions a year, 0.25 m ray grid (about 65,000 rays per direction, about 16 M rays a year), or a 1 M-voxel grid at 0.5 m.
- Optimised CPU: 16 cores at 10–30 M ray-crown traversals per second per core *(unverified)*.
- Desktop GPU through compute shaders (no hardware ray-tracing cores in WebGPU): 1–3 G simple rays per second *(unverified)*.
- Integrated or phone GPU: 5–10× below a desktop GPU *(unverified)*.

**1. Where the work sits.**

| Part | Share of cost | Data-parallel? |
|---|---|---|
| Crown ray intersections, sun (about 200 directions) | Dominant | Yes: rays are independent. Each ray's segments are sequential, but short. |
| Sky (46 directions) | About 18% | Same kernel as the sun |
| Floor cells | Same rays, last segment | Yes |
| Seedling map | Small | Yes: a gather per seedling |
| Per-crown, per-cell accumulation | Small | Reduction: needs atomics or a deterministic tree reduction |
| BVH or voxel build | Once a year | Mostly parallel; a BVH build is partly serial |
| Year loop (light, carbon, growth, mortality) | — | Serial between years, so a GPU can only speed up work within a year |

**2. Speed-up per stand-year (estimates, not measured).**

| Method, platform | Year 10 (about 10,000 stems) | Year 40 | Year 100 |
|---|---|---|---|
| Ray cast, desktop GPU vs 16-core CPU | 3–10× | 3–8× | 2–5× |
| Voxel (ranked first), desktop GPU vs 16-core CPU | 5–15× | Same; cost does not depend on stems | Same |
| Phone GPU vs that phone's CPU | 1.5–4× | 1.5–3× | about 1–2× |
| Phone GPU vs desktop CPU | below 1× | below 1× | below 1× |

- **Transfer per year:** crowns up, about 0.6 MB (10,000 × about 64 B); per-crown-cell and floor results down, about 0.6 MB. Over PCIe that is about 0.1 ms; on integrated GPUs it is near zero.
- **Launch overhead:** about 5–20 µs per dispatch natively, more in the browser *(unverified)*. It is negligible only if all directions go in one dispatch.
- **Readback:** the per-year synchronisation costs about 0.5–2 ms in WebGPU *(unverified)*.

**3. Break-even.**
- A GPU wins when one dispatch holds at least about 10⁵–10⁶ independent rays or voxel columns, and the yearly synchronisation is under about 10% of the year's compute. In practice that means more than about 10–50 ms of all-core CPU light work per year.
- One stand reaches that only with all 250 directions batched. Per direction (65,000 rays) it is borderline.
- The optimiser is different: it already runs one stand per CPU core. A GPU beats that only by batching many stands per dispatch.

**4. Determinism and parity.** Sources of divergence:
1. Precision: the engine is f64, but WGSL has no general f64. This is the largest source.
2. Fused multiply-add: the shader compiler may contract operations; Rust does not by default.
3. Transcendentals: `exp` accuracy is implementation-defined, within the WGSL bounds in ULPs *(unverified)*.
4. Reduction order: float atomics or unordered adds per crown.
5. Cancellation in the chord quadratic near tangency.

Mitigations:
- Robust quadratic form (q = −½(b + sign(b)·√Δ)).
- Integer hash RNG (for example PCG) identical on both sides.
- Fixed-point integer atomics, or per-ray buffers with a fixed-order reduction.

Proposed tolerance per year of light:

| Quantity | Tolerance |
|---|---|
| Per-crown absorbed light, crowns above 10⁻³ of the maximum | median ≤ 10⁻⁴ relative; maximum ≤ 10⁻³ |
| Floor cells | ≤ 10⁻⁵ absolute |
| Stand total | ≤ 10⁻⁶ relative |

Over whole runs, mortality draws make small differences grow, so require statistical equivalence (PLAN_V4 §10), not identical stands.

Test:
- One light year on the two-sphere case, the raycount scene and the dense year-10 scene.
- Then 20 seeds × 230 years on each platform. Every target output's mean must agree within 2 seed standard errors, and its distribution must pass a two-sample KS test.

**5. Portability.**

| Option | Fit | Cost |
|---|---|---|
| wgpu + WGSL | One shader serves Vulkan, Metal and DX12 natively and WebGPU in the browser. Best fit for a Rust engine that must also run in the browser and on phones. | f32 only, integer-only atomics, browser buffer-size limits *(unverified)*, uneven phone WebGPU support *(unverified)*. |
| Vulkan or Metal directly | Native only | Two native code paths, with no browser gain |
| CUDA | Fastest, best tools, Nvidia only | No browser or phones. A second engine to keep at parity; justified only for a dedicated optimiser machine. |

**6. Recommendation: defer.**
- Build and validate the f64 CPU reference first, then pick the approximation.
- The optimiser already scales across CPU cores, and phone GPUs do not beat desktop CPUs.
- This matches the PLAN_V4 decision (GPU after phase 6).
- Triggers to revisit:
  - the chosen approximation still costs more than 0.5 s per stand-year on the CPU, or
  - the browser needs more than about 1 s of light per simulated year on target devices, or
  - light is more than 70% of a year's time after the approximation.
