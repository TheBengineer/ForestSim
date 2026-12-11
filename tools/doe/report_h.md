# Tuning results

Runs scored: 96 (stages h1, h2). Horizon 250 years, seed 1, light c2, pasture start.

## Best point

Stage h1, point h1_061: loss 1.5743, RMSE log BA 1.404, RMSE log TPA 1.085, 128 comparisons.

| parameter | best value | registry value |
|---|---|---|
| root_leaf_ratio | 1.47502 | 1.0 |
| fine_root_turnover | 0.972779 | 1.0 |
| stem_fraction | 0.456302 | 0.6 |
| clumping | 0.838699 | 0.8 |
| leaf_area_density_m2_m3 | 0.569165 | 0.25 |
| background_mortality | 0.00801654 | 0.01 |
| mort_intercept | -19.6414 | -5.0 |
| mort_growth_slope | -46.5024 | -10.0 |
| mort_reserve_slope | 7.58312 | 10.0 |
| mort_size_rate_at_ref | 0.0259716 | 0.005 |
| seed_input | 0.0652545 | 0.05 |
| dispersal_scale_m | 61.1118 | 20.0 |
| local_fecundity_per_m2_ba | 313.246 | 200 |
| mast_probability | 0.190582 | 0.2 |
| mast_multiplier | 1.50302 | 4.0 |
| spring_s_max | 0.95874 | 0.9 |
| summer_s_max | 0.938195 | 0.9 |
| spring_half_rel_light | 0.331474 | 0.05 |
| summer_half_rel_light | 0.35287 | 0.05 |
| height_growth_max_m_per_yr | 1.60525 | 0.5 |
| height_growth_half_rel_light | 0.301405 | 0.2 |
| hd_open_hd | 60.9585 | 60 |
| hd_shade_gain | 14.3216 | 20 |
| hd_lo | 30.381 | 40 |
| hd_hi_conifer | 132.2 | 110 |
| hd_hi_hardwood | 112.294 | 90 |
| leaf_keep_margin_g_c | -7.33367 | 0 |
| history_years | 6 | 5 |
| lateral_penalty_exp | 1.60977 | 2 |

## Top 10

| rank | stage | point | loss | RMSE log BA | RMSE log TPA |
|---|---|---|---|---|---|
| 1 | h1 | h1_061 | 1.5743 | 1.404 | 1.085 |
| 2 | h1 | h1_023 | 1.8699 | 1.609 | 1.073 |
| 3 | h2 | h2_007 | 1.8753 | 1.472 | 1.259 |
| 4 | h2 | h2_014 | 2.1393 | 1.652 | 1.245 |
| 5 | h1 | h1_049 | 2.1796 | 1.661 | 1.266 |
| 6 | h2 | h2_028 | 2.2557 | 1.738 | 1.220 |
| 7 | h2 | h2_002 | 2.8955 | 1.954 | 1.404 |
| 8 | h2 | h2_029 | 3.3808 | 2.067 | 1.578 |
| 9 | h2 | h2_026 | 3.6814 | 2.129 | 1.683 |
| 10 | h1 | h1_030 | 3.8963 | 2.233 | 1.676 |

## Parameter effects

Standardised slope of the loss on each parameter: the sign is the direction (positive means a higher value raises the loss), the size is the strength. Estimated from the scored runs, so it is a rough guide.

| parameter | slope (loss per SD) |
|---|---|
| height_growth_max_m_per_yr | -4.3001 |
| spring_s_max | -3.0896 |
| summer_s_max | -2.6513 |
| mort_growth_slope | +2.3745 |
| summer_half_rel_light | +2.3180 |
| stem_fraction | -2.0694 |
| hd_lo | +2.0083 |
| hd_hi_conifer | -1.8522 |
| clumping | -1.8078 |
| dispersal_scale_m | +1.6074 |
| mort_reserve_slope | +1.3810 |
| seed_input | -1.3806 |
| leaf_area_density_m2_m3 | -1.3794 |
| hd_open_hd | -1.2826 |
| mort_intercept | +1.2174 |
| leaf_keep_margin_g_c | -1.1052 |
| hd_hi_hardwood | +0.8832 |
| local_fecundity_per_m2_ba | +0.8665 |
| height_growth_half_rel_light | +0.8434 |
| root_leaf_ratio | +0.8014 |
| hd_shade_gain | -0.6843 |
| background_mortality | +0.6796 |
| mast_multiplier | -0.6519 |
| mast_probability | +0.5910 |
| spring_half_rel_light | +0.5077 |
| fine_root_turnover | +0.3521 |
| history_years | -0.3373 |
| lateral_penalty_exp | +0.2666 |
| mort_size_rate_at_ref | -0.0718 |
