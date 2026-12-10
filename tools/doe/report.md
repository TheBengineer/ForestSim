# Tuning results

Runs scored: 128 (stages s1, s2, s3). Horizon 250 years, seed 1, light c2, pasture start.

## Best point

Stage s3, point s3_008: loss 0.7141, RMSE log BA 0.988, RMSE log TPA 0.673, 128 comparisons.

| parameter | best value | registry value |
|---|---|---|
| root_leaf_ratio | 1.21571 | 1.0 |
| fine_root_turnover | 0.631896 | 1.0 |
| stem_fraction | 0.717988 | 0.6 |
| clumping | 0.87239 | 0.8 |
| leaf_area_density_m2_m3 | 0.473001 | 0.25 |
| background_mortality | 0.00341173 | 0.01 |
| mort_intercept | -8.7947 | -5.0 |
| mort_growth_slope | -28.5787 | -10.0 |
| mort_reserve_slope | 9.33359 | 10.0 |
| mort_size_rate_at_ref | 0.0252591 | 0.005 |
| seed_input | 0.0833152 | 0.05 |
| dispersal_scale_m | 76.5802 | 20.0 |
| local_fecundity_per_m2_ba | 242.207 | 200.0 |
| mast_probability | 0.0212555 | 0.2 |
| mast_multiplier | 1.52544 | 4.0 |
| spring_s_max | 0.973791 | 0.9 |
| summer_s_max | 0.808619 | 0.9 |
| spring_half_rel_light | 0.448982 | 0.05 |
| summer_half_rel_light | 0.589639 | 0.05 |
| height_growth_max_m_per_yr | 1.25482 | 0.5 |
| height_growth_half_rel_light | 0.0204614 | 0.2 |

## Top 10

| rank | stage | point | loss | RMSE log BA | RMSE log TPA |
|---|---|---|---|---|---|
| 1 | s3 | s3_008 | 0.7141 | 0.988 | 0.673 |
| 2 | s2 | s2_008 | 1.2451 | 1.252 | 0.960 |
| 3 | s1 | s1_061 | 1.6205 | 1.421 | 1.105 |
| 4 | s1 | s1_023 | 1.7425 | 1.519 | 1.085 |
| 5 | s1 | s1_049 | 2.0616 | 1.637 | 1.202 |
| 6 | s1 | s1_030 | 2.6709 | 1.919 | 1.288 |
| 7 | s2 | s2_004 | 2.6986 | 1.898 | 1.339 |
| 8 | s3 | s3_025 | 2.8199 | 1.894 | 1.433 |
| 9 | s2 | s2_025 | 2.9110 | 1.885 | 1.507 |
| 10 | s2 | s2_010 | 2.9269 | 1.853 | 1.555 |

## Parameter effects

Standardised slope of the loss on each parameter: the sign is the direction (positive means a higher value raises the loss), the size is the strength. Estimated from the scored runs, so it is a rough guide.

| parameter | slope (loss per SD) |
|---|---|
| height_growth_max_m_per_yr | -4.3135 |
| spring_s_max | -3.2790 |
| stem_fraction | -2.8048 |
| summer_s_max | -2.4184 |
| leaf_area_density_m2_m3 | -2.3536 |
| mort_reserve_slope | +2.1783 |
| height_growth_half_rel_light | +1.6392 |
| summer_half_rel_light | +1.5697 |
| mort_growth_slope | +1.5616 |
| root_leaf_ratio | -0.9551 |
| local_fecundity_per_m2_ba | -0.9065 |
| clumping | -0.7172 |
| seed_input | -0.6521 |
| mort_size_rate_at_ref | -0.6464 |
| spring_half_rel_light | -0.6086 |
| background_mortality | -0.4412 |
| mort_intercept | -0.2202 |
| fine_root_turnover | -0.1313 |
| mast_probability | -0.0658 |
| mast_multiplier | -0.0612 |
| dispersal_scale_m | +0.0526 |
