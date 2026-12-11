# Tuning results

Runs scored: 64 (stages k1). Horizon 250 years, seed 1, light c2, pasture start.

## Best point

Stage k1, point k1_034: loss 1.1653, RMSE log BA 1.274, RMSE log TPA 0.842, 128 comparisons.

| parameter | best value | registry value |
|---|---|---|
| root_leaf_ratio | 0.557948 | 1.0 |
| fine_root_turnover | 0.640174 | 1.0 |
| stem_fraction | 0.718731 | 0.6 |
| clumping | 0.647065 | 0.8 |
| leaf_area_density_m2_m3 | 0.533512 | 0.25 |
| background_mortality | 0.0103543 | 0.01 |
| mort_intercept | -12.5824 | -5.0 |
| mort_growth_slope | -44.2539 | -10.0 |
| mort_reserve_slope | 21.137 | 10.0 |
| mort_size_rate_at_ref | 0.0122399 | 0.005 |
| seed_input | 0.140336 | 0.05 |
| dispersal_scale_m | 89.2742 | 20.0 |
| local_fecundity_per_m2_ba | 412.49 | 200 |
| mast_probability | 0.0321439 | 0.2 |
| mast_multiplier | 1.06222 | 4.0 |
| spring_s_max | 0.383811 | 0.9 |
| summer_s_max | 0.967495 | 0.9 |
| spring_half_rel_light | 0.665732 | 0.05 |
| summer_half_rel_light | 0.94161 | 0.05 |
| height_growth_max_m_per_yr | 1.74376 | 0.5 |
| height_growth_half_rel_light | 0.0202149 | 0.2 |
| par_scale | 5.0454 | 3.5 |
| demo_initial_shade | 0.65504 | 0.3 |
| crown_base_frac_conifer | 0.0859318 | 0.3 |
| crown_base_frac_hardwood | 0.577156 | 0.4 |
| stem_form_factor | 0.499352 | 0.5 |
| demo_initial_reserve_frac | 0.762129 | 0.5 |
| demo_dbh_min_cm | 33.0308 | 10 |
| demo_dbh_range_cm | 38.9323 | 15 |
| leaf_projection_g | 0.718428 | 0.5 |

## Top 10

| rank | stage | point | loss | RMSE log BA | RMSE log TPA |
|---|---|---|---|---|---|
| 1 | k1 | k1_034 | 1.1653 | 1.274 | 0.842 |
| 2 | k1 | k1_022 | 2.4291 | 1.807 | 1.262 |
| 3 | k1 | k1_008 | 3.0663 | 2.029 | 1.419 |
| 4 | k1 | k1_040 | 4.5333 | 2.449 | 1.752 |
| 5 | k1 | k1_028 | 6.1847 | 2.790 | 2.142 |
| 6 | k1 | k1_010 | 6.3944 | 2.752 | 2.283 |
| 7 | k1 | k1_015 | 7.2677 | 3.079 | 2.248 |
| 8 | k1 | k1_017 | 9.1066 | 3.207 | 2.816 |
| 9 | k1 | k1_030 | 9.2543 | 3.227 | 2.845 |
| 10 | k1 | k1_012 | 9.5834 | 2.514 | 3.584 |

## Parameter effects

Standardised slope of the loss on each parameter: the sign is the direction (positive means a higher value raises the loss), the size is the strength. Estimated from the scored runs, so it is a rough guide.

| parameter | slope (loss per SD) |
|---|---|
| height_growth_max_m_per_yr | -3.7639 |
| summer_s_max | -2.7059 |
| leaf_area_density_m2_m3 | -2.5302 |
| mort_reserve_slope | +1.8440 |
| demo_dbh_min_cm | -1.8219 |
| stem_form_factor | -1.4387 |
| spring_s_max | -1.4236 |
| par_scale | -1.1520 |
| crown_base_frac_conifer | -1.1179 |
| dispersal_scale_m | -1.1024 |
| demo_initial_shade | -1.0848 |
| leaf_projection_g | -0.9993 |
| stem_fraction | -0.8735 |
| summer_half_rel_light | -0.8343 |
| demo_dbh_range_cm | -0.8103 |
| clumping | +0.7177 |
| background_mortality | +0.6080 |
| mast_multiplier | +0.5238 |
| seed_input | -0.4297 |
| demo_initial_reserve_frac | -0.4012 |
| mort_size_rate_at_ref | +0.3983 |
| mast_probability | -0.3135 |
| height_growth_half_rel_light | +0.2538 |
| crown_base_frac_hardwood | -0.1884 |
| mort_intercept | -0.1807 |
| mort_growth_slope | +0.1753 |
| fine_root_turnover | -0.1647 |
| local_fecundity_per_m2_ba | +0.1343 |
| root_leaf_ratio | +0.1246 |
| spring_half_rel_light | -0.1161 |
