"""Robustness check: vary extinction K and stand seed; compare single south pass at several altitudes."""
import importlib.util, sys
import numpy as np

results = []
for seed in [7, 11]:
    for K in [0.3, 0.5, 0.8]:
        src = open('/home/ben/projects/ForestSim/tools/tuning/experiments/sun_approx.py').read()
        src = src.replace('RNG_SEED = 40, 30.0, 7', f'RNG_SEED = 40, 30.0, {seed}')
        src = src.replace('K = 0.5 ', f'K = {K} ')
        src = src.replace('print(', '(lambda *a, **k: None)(')  # silence module prints
        g = {}
        exec(compile(src, 'sun_approx', 'exec'), g)
        truth, W, approx = g['truth'], g['W_DAY'], g['approx_map']
        def corr(m): return np.corrcoef(truth, m)[0, 1]
        row = {'seed': seed, 'K': K}
        for alt in [30, 36, 46, 60, 90]:
            row[f'S{alt}'] = corr(W * approx(alt, 0.0))
        for alt in [36, 46]:
            row[f'SE+SW{alt}'] = corr(0.5 * W * approx(alt, 45.0) + 0.5 * W * approx(alt, -45.0))
        results.append(row)

keys = list(results[0].keys())
print(' '.join(f'{k:>9s}' for k in keys))
for r in results:
    print(' '.join(f'{r[k]:9.3f}' if isinstance(r[k], float) else f'{r[k]:9d}' for k in keys))
