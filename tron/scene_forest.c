/*
 * scene_forest.c - a forest grows on a seeded landscape, then logging crews manage it.
 *
 * Phase 1, growth (180 s, about 720 years): hills, a sea and rivers. A sparse forest establishes:
 * trees age a year at a time, seed their neighbours, die of age and of crowding, and burn when
 * lightning starts a fire that spreads through the canopy. Health (stocking, less crowding) climbs
 * as the canopy fills in.
 *
 * Phase 2, management (180 s): the land is divided into stands. Logging crews go to the stands with
 * the most mature timber that a road can reach. Roads are laid by a cheapest-path search: flat ground,
 * forest and rock cost more, water is impassable. The crews fell the oldest trees; logs wait for a
 * sawmill on a river, and a second or third mill goes up where the logs pile up. Felled cells are
 * replanted while the cash lasts; otherwise the forest regenerates from seed.
 *
 * Everything (land, rivers, fires, stands, crew choices) is deterministic from the seed given to init.
 * Design notes: docs/scenes/forest.md. Keys and flags are in main.c; this file implements the Scene
 * interface only.
 */
#include "scene.h"
#include <math.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define GW           120              /* map grid */
#define GH           80
#define NC           (GW * GH)
#define GROW_SECS    180.0f           /* phase 1 */
#define MGMT_SECS    180.0f           /* phase 2 */
#define SCENE_SECS   (GROW_SECS + MGMT_SECS)
#define YEARS_PER_SEC 4.0f            /* simulated years per second, both phases */
#define SEA_LEVEL    0.42f
#define ROCK_LEVEL   0.74f            /* above this height, bare rock: no trees, costly roads */
#define NSTANDS      24
#define MAXCREW      3
#define MAXMILLS     4
#define MATURE       60               /* age at which a tree can be felled */
#define ASH_YEARS    30
#define BURNING      255
#define LOG_LINES    5
#define CREW_SPEED   14.0f            /* cells per second */
#define CUT_PER_YEAR 4                /* trees a crew fells per year on site */
#define ROAD_PER_YEAR 2               /* road cells built per year */
#define PLANT_PER_YEAR 10
#define MILL_RATE    8.0f             /* logs a sawmill processes per year */
#define PRICE        3.0f             /* cash per processed log */
#define START_CASH   240.0f
#define MILL_COST    80.0f
#define ROAD_COST    2.0f
#define PLANT_COST   0.5f
#define WAGE         0.3f             /* per crew per year */
#define INF_COST     (1 << 29)

enum { JOB_NONE, JOB_STAND, JOB_MILL };

static const int DX4[4] = { 1, 0, -1, 0 }, DY4[4] = { 0, 1, 0, -1 };
static const int DX8[8] = { 1, 1, 0, -1, -1, -1, 0, 1 }, DY8[8] = { 0, 1, 1, 1, 0, -1, -1, -1 };

typedef struct { int stand; float x, y; } Crew;   /* stand -1 = idle at the first sawmill */

/* ---- world ---- */
static float   elev[NC], fert[NC];               /* fert: 0 for water and rock */
static uint8_t water[NC];                        /* sea or river */
static uint8_t age[NC];                          /* 0 = no tree, else the tree's age in years */
static uint8_t burn[NC];                         /* BURNING, or years of ash left */
static uint8_t stump[NC];                        /* felled, not yet replanted */
static uint8_t road[NC], mill[NC];
static int     stand[NC];                        /* -1 = no stand (before management, or water) */
static int     dwater[NC], qbuf[NC];             /* generation scratch */

/* ---- management ---- */
static int   st_trees[NSTANDS], st_mat[NSTANDS], st_access[NSTANDS], st_retry[NSTANDS];
static float st_cx[NSTANDS], st_cy[NSTANDS];
static Crew  crews[MAXCREW];
static int   ncrews, nmills, mill_cell[MAXMILLS], mill_retry;
static int   job_active, job_kind, job_goal, job_pos, job_len;
static int   jpath[NC];
static int   cost_c[NC], parent_c[NC], tmpp[NC];
static int   rq[NC], rq_h, rq_n;                 /* felled cells waiting to be replanted (ring) */
static float cash, logs_pending, logs_cut, revenue, planted;
static int   cut_trees, road_cells, burnt_total;
static char  logtxt[LOG_LINES][72];
static int   nlog;

/* ---- stats (recomputed every year) ---- */
static int   s_trees, s_land, s_hist[5];
static float s_canopy, s_health, s_mean_age;

/* ---- run state ---- */
static uint32_t rs = 1;
static unsigned int run_seed;
static float g_time, year_acc;
static int   year, phase;

/* ---- random: xorshift32 reseeded from the init seed ---- */
static uint32_t rnd_u32(void) { rs ^= rs << 13; rs ^= rs >> 17; rs ^= rs << 5; return rs; }
static float frnd(void) { return (float)(rnd_u32() >> 8) * (1.0f / 16777216.0f); }
static float frand(float a, float b) { return a + (b - a) * frnd(); }
static int irnd(int n) { return (int)(frnd() * (float)n); }

/* ---- value noise ---- */
static float vhash(int x, int y, uint32_t s) {
    uint32_t h = (uint32_t)x * 374761393u + (uint32_t)y * 668265263u + s * 2246822519u;
    h = (h ^ (h >> 13)) * 1274126177u;
    return (float)((h ^ (h >> 16)) & 0xffffff) / 16777215.0f;
}
static float vnoise(float x, float y, uint32_t s) {
    int xi = (int)floorf(x), yi = (int)floorf(y);
    float fx = x - xi, fy = y - yi;
    fx = fx * fx * (3 - 2 * fx);
    fy = fy * fy * (3 - 2 * fy);
    float a = vhash(xi, yi, s), b = vhash(xi + 1, yi, s);
    float c = vhash(xi, yi + 1, s), d = vhash(xi + 1, yi + 1, s);
    return a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy;
}
static float fbm(float x, float y, uint32_t s) {
    float v = 0, amp = 0.5f, f = 1;
    for (uint32_t o = 0; o < 4; o++) {
        v += amp * vnoise(x * f, y * f, s + o);
        amp *= 0.5f;
        f *= 2;
    }
    return v / 0.9375f;
}

static Color lerpc(Color a, Color b, float t) {
    if (t < 0) t = 0;
    if (t > 1) t = 1;
    return (Color){ (unsigned char)(a.r + (b.r - a.r) * t), (unsigned char)(a.g + (b.g - a.g) * t),
                    (unsigned char)(a.b + (b.b - a.b) * t), 255 };
}

static void add_log(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(logtxt[nlog % LOG_LINES], sizeof logtxt[0], fmt, ap);
    va_end(ap);
    nlog++;
}

static int nbr_trees(int x, int y) {
    int n = 0;
    for (int d = 0; d < 8; d++) {
        int nx = x + DX8[d], ny = y + DY8[d];
        if (nx >= 0 && ny >= 0 && nx < GW && ny < GH && age[ny * GW + nx] > 0) n++;
    }
    return n;
}

/* ---- generation: elevation, sea, rivers, moisture, first trees ---- */
static void generate_land(void) {
    uint32_t s1 = rnd_u32(), s2 = rnd_u32();
    float ox = frand(0, 40), oy = frand(0, 40), ox2 = frand(0, 40), oy2 = frand(0, 40);
    for (int y = 0; y < GH; y++)
        for (int x = 0; x < GW; x++) {
            int i = y * GW + x;
            int ex = x < GW - 1 - x ? x : GW - 1 - x, ey = y < GH - 1 - y ? y : GH - 1 - y;
            if (ey < ex) ex = ey;
            float edge = ex < 10 ? (10 - ex) / 10.0f : 0.0f;      /* the coast: the map edge sinks */
            elev[i] = fbm(x / 24.0f + ox, y / 24.0f + oy, s1) - 0.3f * edge;
            water[i] = elev[i] < SEA_LEVEL;
            fert[i] = 0.3f + 0.7f * fbm(x / 12.0f + ox2, y / 12.0f + oy2, s2);
            if (elev[i] > ROCK_LEVEL) fert[i] = 0.0f;
        }

    /* rivers: from high ground, run downhill until they meet water */
    for (int r = 0; r < 6; r++) {
        int i = -1;
        for (int tries = 0; tries < 400 && i < 0; tries++) {
            int c = irnd(NC);
            if (!water[c] && elev[c] > 0.6f && fert[c] > 0) i = c;
        }
        if (i < 0) continue;
        for (int step = 0; step < 400 && !water[i]; step++) {
            water[i] = 1;
            int x = i % GW, y = i / GW, best = -1;
            float be = elev[i];
            for (int d = 0; d < 8; d++) {
                int nx = x + DX8[d], ny = y + DY8[d];
                if (nx < 0 || ny < 0 || nx >= GW || ny >= GH) continue;
                int j = ny * GW + nx;
                float e = elev[j] + frnd() * 0.02f;               /* a little wander */
                if (e < be) { be = e; best = j; }
            }
            if (best < 0) break;                                  /* a lake: the river ends */
            i = best;
        }
    }
    for (int i = 0; i < NC; i++) if (water[i]) fert[i] = 0.0f;

    /* moisture: fertile ground near water is richer */
    int qh = 0, qt = 0;
    for (int i = 0; i < NC; i++) {
        dwater[i] = water[i] ? 0 : -1;
        if (water[i]) qbuf[qt++] = i;
    }
    while (qh < qt) {
        int i = qbuf[qh++], x = i % GW, y = i / GW;
        for (int d = 0; d < 4; d++) {
            int nx = x + DX4[d], ny = y + DY4[d];
            if (nx < 0 || ny < 0 || nx >= GW || ny >= GH) continue;
            int j = ny * GW + nx;
            if (dwater[j] < 0) { dwater[j] = dwater[i] + 1; qbuf[qt++] = j; }
        }
    }
    for (int i = 0; i < NC; i++) {
        if (water[i] || fert[i] <= 0) continue;
        int d = dwater[i] < 0 ? 20 : dwater[i];
        float m = d <= 2 ? 1.0f : fmaxf(0.35f, 1.0f - (d - 2) / 12.0f);
        fert[i] *= m;
    }

    /* the first trees: a sparse scatter over the fertile ground */
    for (int i = 0; i < NC; i++)
        if (!water[i] && fert[i] > 0.3f && frnd() < 0.08f) age[i] = (uint8_t)(3 + irnd(40));
}

/* ---- stands and access ---- */
static void make_stands(void) {
    int sx[NSTANDS], sy[NSTANDS];
    for (int k = 0; k < NSTANDS; k++) {
        int c = irnd(NC);
        for (int tries = 0; tries < 10000 && (water[c] || fert[c] <= 0); tries++) c = irnd(NC);
        sx[k] = c % GW;
        sy[k] = c / GW;
    }
    float sumx[NSTANDS] = { 0 }, sumy[NSTANDS] = { 0 };
    int cnt[NSTANDS] = { 0 };
    for (int i = 0; i < NC; i++) {
        stand[i] = -1;
        if (water[i] || fert[i] <= 0) continue;
        int x = i % GW, y = i / GW, best = 0, bd = 1 << 30;
        for (int k = 0; k < NSTANDS; k++) {
            int dx = x - sx[k], dy = y - sy[k], d = dx * dx + dy * dy;
            if (d < bd) { bd = d; best = k; }
        }
        stand[i] = best;
        sumx[best] += x + 0.5f;
        sumy[best] += y + 0.5f;
        cnt[best]++;
    }
    for (int s = 0; s < NSTANDS; s++) {
        st_cx[s] = cnt[s] ? sumx[s] / cnt[s] : sx[s] + 0.5f;
        st_cy[s] = cnt[s] ? sumy[s] / cnt[s] : sy[s] + 0.5f;
    }
}

static void stand_stats(void) {
    memset(st_trees, 0, sizeof st_trees);
    memset(st_mat, 0, sizeof st_mat);
    for (int i = 0; i < NC; i++) {
        int s = stand[i];
        if (s < 0 || age[i] == 0) continue;
        st_trees[s]++;
        if (age[i] >= MATURE) st_mat[s]++;
    }
}

/* a stand is accessible when a road or sawmill touches it */
static void update_access(void) {
    memset(st_access, 0, sizeof st_access);
    for (int i = 0; i < NC; i++) {
        if (!road[i] && !mill[i]) continue;
        if (stand[i] >= 0) st_access[stand[i]] = 1;
        int x = i % GW, y = i / GW;
        for (int d = 0; d < 4; d++) {
            int nx = x + DX4[d], ny = y + DY4[d];
            if (nx < 0 || ny < 0 || nx >= GW || ny >= GH) continue;
            int s = stand[ny * GW + nx];
            if (s >= 0) st_access[s] = 1;
        }
    }
}

static int claimed(int s) {
    for (int c = 0; c < ncrews; c++) if (crews[c].stand == s) return 1;
    return 0;
}

static float mill_dist(float x, float y) {
    float best = 1e9f;
    for (int m = 0; m < nmills; m++) {
        float dx = (mill_cell[m] % GW) + 0.5f - x, dy = (mill_cell[m] / GW) + 0.5f - y;
        float d = sqrtf(dx * dx + dy * dy);
        if (d < best) best = d;
    }
    return best;
}

static int river_adjacent(int i) {
    int x = i % GW, y = i / GW;
    for (int d = 0; d < 4; d++) {
        int nx = x + DX4[d], ny = y + DY4[d];
        if (nx < 0 || ny < 0 || nx >= GW || ny >= GH) continue;
        int j = ny * GW + nx;
        if (water[j] && elev[j] >= SEA_LEVEL) return 1;
    }
    return 0;
}

/* the land cell nearest (cx, cy) that a sawmill can go on: on a river bank if river is set */
static int site_near(float cx, float cy, int river) {
    int best = -1;
    float bd = 1e9f;
    for (int i = 0; i < NC; i++) {
        if (water[i] || fert[i] <= 0 || road[i] || mill[i]) continue;
        if (river && !river_adjacent(i)) continue;
        float dx = (i % GW) + 0.5f - cx, dy = (i / GW) + 0.5f - cy;
        float d = dx * dx + dy * dy;
        if (d < bd) { bd = d; best = i; }
    }
    return best;
}

/* ---- roads: cheapest path from the road and mill network to a goal ---- */
static int is_goal(int kind, int goal, int i) {
    return kind == JOB_STAND ? stand[i] == goal : i == goal;
}

/* Bellman-style relaxation from every road and mill cell; the path to the cheapest goal
   is copied to jpath (for JOB_MILL the goal cell itself is left free for the mill). */
static int plan_road(int kind, int goal) {
    for (int i = 0; i < NC; i++) {
        cost_c[i] = INF_COST;
        parent_c[i] = -1;
        if (!water[i] && (road[i] || mill[i])) cost_c[i] = 0;
    }
    int changed = 1, sweeps = 0;
    while (changed && sweeps < 400) {
        changed = 0;
        sweeps++;
        for (int k = 0; k < NC; k++) {
            int i = (sweeps & 1) ? NC - 1 - k : k;
            if (water[i] || cost_c[i] == 0) continue;
            int x = i % GW, y = i / GW;
            for (int d = 0; d < 4; d++) {
                int nx = x + DX4[d], ny = y + DY4[d];
                if (nx < 0 || ny < 0 || nx >= GW || ny >= GH) continue;
                int j = ny * GW + nx;
                if (water[j] || cost_c[j] >= INF_COST) continue;
                int step = 1 + (age[i] > 0 ? 2 : 0) + (fert[i] <= 0 ? 6 : 0)
                         + (int)(fabsf(elev[i] - elev[j]) * 40.0f);
                if (cost_c[j] + step < cost_c[i]) { cost_c[i] = cost_c[j] + step; parent_c[i] = j; changed = 1; }
            }
        }
    }
    int g = -1, gc = INF_COST;
    for (int i = 0; i < NC; i++) {
        if (water[i] || cost_c[i] == 0 || cost_c[i] >= INF_COST || !is_goal(kind, goal, i)) continue;
        if (cost_c[i] < gc) { gc = cost_c[i]; g = i; }
    }
    if (g < 0) return 0;
    int n = 0;
    for (int i = g; i >= 0 && cost_c[i] > 0; i = parent_c[i]) tmpp[n++] = i;   /* tmpp[0] = goal */
    int skip = kind == JOB_MILL ? 1 : 0;
    job_len = n - skip;
    for (int k = 0; k < job_len; k++) jpath[k] = tmpp[n - 1 - k];
    return 1;
}

static int start_job(int kind, int goal) {
    if (!plan_road(kind, goal)) return 0;
    job_active = 1;
    job_kind = kind;
    job_goal = goal;
    job_pos = 0;
    return 1;
}

static void build_road_step(void) {
    if (!job_active) return;
    int built = 0;
    while (job_pos < job_len && built < ROAD_PER_YEAR) {
        int i = jpath[job_pos];
        if (!road[i]) {
            if (cash < ROAD_COST) break;
            road[i] = 1;
            age[i] = 0;
            stump[i] = 0;
            cash -= ROAD_COST;
            road_cells++;
        }
        job_pos++;
        built++;
    }
    if (job_pos < job_len) return;
    job_active = 0;
    if (job_kind == JOB_MILL && nmills < MAXMILLS) {
        int i = job_goal;
        mill[i] = 1;
        age[i] = 0;
        mill_cell[nmills++] = i;
        cash -= MILL_COST;
        add_log("sawmill %d opens on the river", nmills);
    } else if (job_kind == JOB_STAND) {
        add_log("road reaches stand %d", job_goal);
    }
}

/* ---- crews ---- */
static void choose_stand(int c) {
    int best = -1;
    float bs = 0;
    for (int s = 0; s < NSTANDS; s++) {
        if (st_mat[s] < 3 || !st_access[s] || st_retry[s] > year || claimed(s)) continue;
        float sc = st_mat[s] / (3.0f + mill_dist(st_cx[s], st_cy[s]) / 12.0f);
        if (sc > bs) { bs = sc; best = s; }
    }
    if (best >= 0) {
        crews[c].stand = best;
        add_log("crew %d heads for stand %d", c + 1, best);
        return;
    }
    if (job_active) return;
    int target = -1;   /* no stand reachable: survey a road to the richest one that is not */
    for (int s = 0; s < NSTANDS; s++) {
        if (st_mat[s] < 3 || st_access[s] || st_retry[s] > year || claimed(s)) continue;
        if (target < 0 || st_mat[s] > st_mat[target]) target = s;
    }
    if (target < 0) return;
    if (start_job(JOB_STAND, target)) {
        add_log("road survey toward stand %d", target);
    } else {
        st_retry[target] = year + 40;
        add_log("no road can reach stand %d", target);
    }
}

static int crew_arrived(const Crew *cr) {
    float dx = cr->x - st_cx[cr->stand], dy = cr->y - st_cy[cr->stand];
    return dx * dx + dy * dy < 9.0f;
}

/* fell up to n of the oldest mature trees in stand s; felled cells queue for replanting */
static int cut_stand(int s, int n) {
    int done = 0;
    for (int k = 0; k < n; k++) {
        int best = -1, ba = MATURE - 1;
        for (int i = 0; i < NC; i++)
            if (stand[i] == s && age[i] > ba) { ba = age[i]; best = i; }
        if (best < 0) break;
        float vol = 1.0f + fminf(2.0f, (ba - MATURE) / 40.0f);
        logs_pending += vol;
        logs_cut += vol;
        cut_trees++;
        age[best] = 0;
        stump[best] = 1;
        if (rq_n < NC) { rq[(rq_h + rq_n) % NC] = best; rq_n++; }
        done++;
    }
    return done;
}

static void plan_mill(void) {
    if (job_active || nmills >= MAXMILLS || year < mill_retry || logs_pending < 40.0f || cash < MILL_COST) return;
    int big = -1;
    for (int s = 0; s < NSTANDS; s++)
        if (st_mat[s] >= 3 && (big < 0 || st_mat[s] > st_mat[big])) big = s;
    if (big < 0) return;
    int site = site_near(st_cx[big], st_cy[big], 1);
    if (site < 0) { mill_retry = year + 60; add_log("no river bank for a sawmill"); return; }
    if (start_job(JOB_MILL, site)) add_log("road survey toward a sawmill site");
    else { mill_retry = year + 60; add_log("no road can reach the sawmill site"); }
}

static void mgmt_year(void) {
    cash -= WAGE * (float)ncrews;
    stand_stats();
    update_access();
    build_road_step();
    update_access();
    for (int c = 0; c < ncrews; c++) {
        if (crews[c].stand < 0) choose_stand(c);
        int s = crews[c].stand;
        if (s < 0 || !crew_arrived(&crews[c])) continue;
        st_mat[s] -= cut_stand(s, CUT_PER_YEAR);
        if (st_mat[s] < 3) {
            crews[c].stand = -1;
            add_log("stand %d is cut out", s);
        }
    }
    plan_mill();

    float done = fminf(logs_pending, (float)nmills * MILL_RATE);
    logs_pending -= done;
    cash += done * PRICE;
    revenue += done * PRICE;

    for (int k = 0; k < PLANT_PER_YEAR && rq_n > 0 && cash >= PLANT_COST; k++) {
        int i = rq[rq_h];
        rq_h = (rq_h + 1) % NC;
        rq_n--;
        if (age[i] == 0 && !water[i] && fert[i] > 0 && !road[i] && !mill[i] && burn[i] == 0) {
            age[i] = 1;
            stump[i] = 0;
            cash -= PLANT_COST;
            planted++;
        }
    }
}

static void move_crews(float dt) {
    for (int c = 0; c < ncrews; c++) {
        float tx, ty;
        if (crews[c].stand >= 0) {
            tx = st_cx[crews[c].stand];
            ty = st_cy[crews[c].stand];
        } else if (nmills > 0) {
            tx = (mill_cell[0] % GW) + 0.5f;
            ty = (mill_cell[0] / GW) + 0.5f;
        } else {
            continue;
        }
        float dx = tx - crews[c].x, dy = ty - crews[c].y, d = sqrtf(dx * dx + dy * dy);
        float step = CREW_SPEED * dt;
        if (d <= step) { crews[c].x = tx; crews[c].y = ty; }
        else { crews[c].x += dx / d * step; crews[c].y += dy / d * step; }
    }
}

/* ---- fire: lightning strikes, flame spreads through touching trees, ash regrows ---- */
static void step_fire(float rate) {
    static uint8_t fn[NC];
    memset(fn, 0, sizeof fn);
    for (int i = 0; i < NC; i++) {
        if (burn[i] != BURNING) continue;
        int x = i % GW, y = i / GW;
        for (int d = 0; d < 4; d++) {
            int nx = x + DX4[d], ny = y + DY4[d];
            if (nx < 0 || ny < 0 || nx >= GW || ny >= GH) continue;
            int j = ny * GW + nx;
            if (age[j] > 0 && burn[j] == 0 && frnd() < 0.35f) fn[j] = 1;
        }
    }
    for (int i = 0; i < NC; i++)
        if (burn[i] == BURNING) { age[i] = 0; stump[i] = 0; burn[i] = ASH_YEARS; burnt_total++; }
    for (int i = 0; i < NC; i++)
        if (fn[i] && burn[i] == 0 && age[i] > 0) burn[i] = BURNING;
    for (int i = 0; i < NC; i++)
        if (burn[i] != 0 && burn[i] != BURNING) burn[i]--;
    if (frnd() < rate) {
        int c = irnd(NC);
        if (age[c] >= 15 && burn[c] == 0) {
            burn[c] = BURNING;
            add_log("lightning starts a fire");
        }
    }
}

/* ---- the forest, one year ---- */
static void compute_stats(void) {
    int trees = 0, land = 0, crowded = 0;
    float pot = 0, agesum = 0;
    memset(s_hist, 0, sizeof s_hist);
    for (int y = 0; y < GH; y++)
        for (int x = 0; x < GW; x++) {
            int i = y * GW + x;
            if (!water[i] && fert[i] > 0) { land++; pot += fert[i]; }
            if (age[i] == 0) continue;
            trees++;
            agesum += age[i];
            int k = age[i] <= 20 ? 0 : age[i] <= 40 ? 1 : age[i] <= 60 ? 2 : age[i] <= 80 ? 3 : 4;
            s_hist[k]++;
            if (nbr_trees(x, y) >= 7) crowded++;
        }
    s_trees = trees;
    s_land = land;
    s_canopy = land ? trees / (float)land : 0.0f;
    float stock = pot > 0 ? fminf(1.0f, trees / pot) : 0.0f;
    float crowd = trees ? crowded / (float)trees : 0.0f;
    s_health = 100.0f * stock * (1.0f - 0.5f * crowd);
    s_mean_age = trees ? agesum / trees : 0.0f;
}

static void step_year(void) {
    static uint8_t next[NC];
    memcpy(next, age, sizeof next);
    /* ageing, competition and old-age death; trees also seed their neighbourhood */
    for (int y = 0; y < GH; y++)
        for (int x = 0; x < GW; x++) {
            int i = y * GW + x;
            if (age[i] == 0) continue;
            int n = nbr_trees(x, y);
            float max_age = 60.0f + 120.0f * fert[i];
            float p = 0.0015f + 0.006f * (float)(n > 3 ? n - 3 : 0) + (age[i] > max_age ? 0.05f : 0.0f);
            if (frnd() < p) next[i] = 0;
            else if (age[i] < 255) next[i] = (uint8_t)(age[i] + 1);
        }
    for (int y = 0; y < GH; y++)
        for (int x = 0; x < GW; x++) {
            int i = y * GW + x;
            if (age[i] < 12 || frnd() > 0.12f) continue;
            int nx = x + irnd(7) - 3, ny = y + irnd(7) - 3;
            if (nx < 0 || ny < 0 || nx >= GW || ny >= GH) continue;
            int j = ny * GW + nx;
            if (next[j] == 0 && !water[j] && fert[j] > 0.25f && burn[j] == 0 && !road[j] && !mill[j] && frnd() < fert[j])
                next[j] = 1;
        }
    for (int i = 0; i < NC; i++) {
        age[i] = next[i];
        if (age[i]) stump[i] = 0;
    }
    step_fire(phase == 0 ? 0.004f : 0.006f);
    if (phase == 1) mgmt_year();
    year++;
    compute_stats();
}

/* ---- scene interface ---- */
static void start_mgmt(void) {
    phase = 1;
    make_stands();
    stand_stats();
    int big = 0;
    for (int s = 1; s < NSTANDS; s++) if (st_trees[s] > st_trees[big]) big = s;
    int site = site_near(st_cx[big], st_cy[big], 1);
    if (site < 0) site = site_near(st_cx[big], st_cy[big], 0);
    if (site < 0) return;                       /* no land at all: nothing to manage */
    age[site] = 0;
    mill[site] = 1;
    mill_cell[0] = site;
    nmills = 1;
    ncrews = MAXCREW;
    for (int c = 0; c < ncrews; c++) {
        crews[c].stand = -1;
        crews[c].x = (site % GW) + 0.5f;
        crews[c].y = (site / GW) + 0.5f;
    }
    add_log("the forest is handed to the state");
    add_log("a sawmill goes up on the river");
}

static void forest_init(unsigned int seed) {
    run_seed = seed;
    rs = (uint32_t)seed * 2654435761u + 0x9E3779B9u;
    if (!rs) rs = 1;
    memset(age, 0, sizeof age);
    memset(burn, 0, sizeof burn);
    memset(stump, 0, sizeof stump);
    memset(road, 0, sizeof road);
    memset(mill, 0, sizeof mill);
    memset(water, 0, sizeof water);
    memset(st_retry, 0, sizeof st_retry);
    memset(st_mat, 0, sizeof st_mat);
    memset(st_trees, 0, sizeof st_trees);
    for (int i = 0; i < NC; i++) stand[i] = -1;
    ncrews = 0;
    nmills = 0;
    mill_retry = 0;
    job_active = 0;
    job_kind = JOB_NONE;
    rq_h = rq_n = 0;
    nlog = 0;
    cash = START_CASH;
    logs_pending = logs_cut = revenue = planted = 0;
    cut_trees = road_cells = burnt_total = 0;
    phase = 0;
    year = 0;
    year_acc = 0;
    g_time = 0;
    generate_land();
    compute_stats();
    add_log("the valley is still wild");
}

static void forest_update(float dt) {
    g_time += dt;
    if (phase == 0 && g_time >= GROW_SECS) start_mgmt();
    year_acc += dt * YEARS_PER_SEC;
    while (year_acc >= 1.0f) {
        year_acc -= 1.0f;
        step_year();
    }
    move_crews(dt);
}

static void draw_forest(float t) {
    (void)t;
    int W = GetScreenWidth(), H = GetScreenHeight();
    int pw = (int)(W * 0.24f);
    if (pw < 240) pw = 240;
    if (pw > 340) pw = 340;
    int mapw = W - pw;
    float cs = fminf((float)mapw / GW, (float)H / GH);
    float ox = (mapw - GW * cs) * 0.5f, oy = (H - GH * cs) * 0.5f;
    ClearBackground((Color){ 10, 14, 20, 255 });

    for (int y = 0; y < GH; y++)
        for (int x = 0; x < GW; x++) {
            int i = y * GW + x;
            int x0 = (int)(ox + x * cs), y0 = (int)(oy + y * cs);
            int w = (int)(ox + (x + 1) * cs) - x0, h = (int)(oy + (y + 1) * cs) - y0;
            Color c;
            if (water[i]) c = elev[i] < SEA_LEVEL ? (Color){ 22, 52, 96, 255 } : (Color){ 44, 104, 168, 255 };
            else if (fert[i] <= 0) c = (Color){ 118, 112, 104, 255 };
            else c = lerpc((Color){ 104, 88, 56, 255 }, (Color){ 66, 96, 52, 255 }, fert[i]);
            DrawRectangle(x0, y0, w, h, c);

            if (road[i]) {
                DrawRectangle(x0, y0, w, h, (Color){ 205, 192, 150, 255 });
            } else if (mill[i]) {
                DrawRectangle(x0, y0, w, h, (Color){ 255, 170, 40, 255 });
            } else if (burn[i] == BURNING) {
                DrawRectangle(x0, y0, w, h, (Color){ 255, 110, 40, 255 });
            } else if (burn[i]) {
                DrawRectangle(x0, y0, w, h, (Color){ 52, 48, 44, 255 });
            } else if (stump[i]) {
                DrawRectangle(x0, y0, w, h, (Color){ 120, 84, 44, 255 });
            } else if (age[i]) {
                float a = age[i] / 120.0f;
                Color tc = lerpc((Color){ 150, 228, 120, 255 }, (Color){ 14, 74, 38, 255 }, a);
                float r = cs * (0.42f + 0.5f * fminf(1.0f, age[i] / 40.0f));
                float cx = ox + (x + 0.5f) * cs, cy = oy + (y + 0.5f) * cs;
                DrawRectangleV((Vector2){ cx - r * 0.5f, cy - r * 0.5f }, (Vector2){ r, r }, tc);
            }
            if (phase == 1 && stand[i] >= 0) {
                if (x + 1 < GW && stand[i + 1] != stand[i])
                    DrawRectangle(x0 + w - 1, y0, 1, h, (Color){ 255, 255, 255, 70 });
                if (y + 1 < GH && stand[i + GW] != stand[i])
                    DrawRectangle(x0, y0 + h - 1, w, 1, (Color){ 255, 255, 255, 70 });
            }
        }
    for (int c = 0; c < ncrews; c++) {
        Vector2 p = { ox + crews[c].x * cs, oy + crews[c].y * cs };
        float r = fmaxf(3.0f, cs * 0.7f);
        DrawCircleV(p, r, (Color){ 255, 220, 60, 255 });
        DrawCircleLinesV(p, r, BLACK);
    }
    DrawRectangleLines((int)ox, (int)oy, (int)(GW * cs), (int)(GH * cs), (Color){ 60, 70, 80, 255 });

    /* side panel */
    DrawRectangle(mapw, 0, pw, H, (Color){ 16, 20, 28, 255 });
    DrawLine(mapw, 0, mapw, H, (Color){ 60, 70, 80, 255 });
    int fs = H / 46;
    if (fs < 12) fs = 12;
    int px = mapw + fs, y = fs;
    Color hi = { 150, 230, 130, 255 }, tx = { 200, 210, 220, 255 }, dim = { 120, 132, 142, 255 };
    DrawText(phase == 0 ? "phase 1: growth" : "phase 2: management", px, y, fs + 2, hi);
    y += fs * 2;
    DrawText(TextFormat("year %d", year), px, y, fs, tx);
    y += fs + fs / 3;
    DrawText(TextFormat("trees %d   canopy %.0f%%", s_trees, 100.0f * s_canopy), px, y, fs, tx);
    y += fs + fs / 3;
    DrawText(TextFormat("health %.0f%%   mean age %.0f", s_health, s_mean_age), px, y, fs, tx);
    y += fs + fs / 3;
    DrawText(TextFormat("burned %d trees", burnt_total), px, y, fs, dim);
    y += fs * 2;

    DrawText("age structure", px, y, fs, hi);
    y += fs + fs / 3;
    static const char *labels[5] = { "0-20", "21-40", "41-60", "61-80", "81+" };
    int maxh = 1;
    for (int k = 0; k < 5; k++) if (s_hist[k] > maxh) maxh = s_hist[k];
    int barmax = pw - 2 * fs - fs * 4;
    for (int k = 0; k < 5; k++) {
        DrawText(labels[k], px, y, fs - 2, dim);
        int bw = (int)(barmax * (s_hist[k] / (float)maxh));
        DrawRectangle(px + fs * 4, y + 2, bw, fs - 4, (Color){ 110 + 20 * k, 200 - 20 * k, 90, 255 });
        y += fs;
    }
    y += fs / 2;

    if (phase == 1) {
        int active = 0;
        for (int c = 0; c < ncrews; c++) if (crews[c].stand >= 0) active++;
        DrawText("logging", px, y, fs, hi);
        y += fs + fs / 3;
        DrawText(TextFormat("felled %d trees, %.0f logs", cut_trees, logs_cut), px, y, fs, tx);
        y += fs + fs / 3;
        DrawText(TextFormat("waiting %.0f   sawmills %d/%d", logs_pending, nmills, MAXMILLS), px, y, fs, tx);
        y += fs + fs / 3;
        DrawText(TextFormat("roads %d cells   replanted %.0f", road_cells, planted), px, y, fs, tx);
        y += fs + fs / 3;
        DrawText(TextFormat("cash %.0f   revenue %.0f", cash, revenue), px, y, fs, tx);
        y += fs + fs / 3;
        DrawText(TextFormat("crews at work %d of %d", active, ncrews), px, y, fs, tx);
        y += fs * 2;
    }

    DrawText("log", px, y, fs, hi);
    y += fs + fs / 3;
    for (int k = 0; k < LOG_LINES; k++) {
        int idx = nlog - LOG_LINES + k;
        if (idx < 0) continue;
        DrawText(logtxt[idx % LOG_LINES], px, y, fs - 2, dim);
        y += fs;
    }
}

static void forest_hud(float t) {
    (void)t;
    int fs = GetScreenHeight() / 40;
    DrawText(TextFormat("forest: phase %d, year %d, trees %d, health %.0f%%, seed %u",
                        phase + 1, year, s_trees, s_health, run_seed),
             fs / 2, fs / 2 + 4 * fs + 6, fs, (Color){ 150, 230, 130, 255 });
}

const Scene scene_forest = { "forest", SCENE_SECS, forest_init, forest_update, draw_forest, forest_hud };
