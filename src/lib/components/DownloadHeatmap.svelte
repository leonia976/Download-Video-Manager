<script lang="ts">
  import type { HistoryEntry } from './HistoryPage.svelte';
  import { i18n, t } from '$lib/i18n.svelte';

  let { entries = [] }: { entries: HistoryEntry[] } = $props();

  let rangeDays = $state<30 | 90 | 365>(365);
  let hoveredCell = $state<{ dateStr: string; count: number } | null>(null);

    let MONTHS = $derived([
    t('hm.m.jan'),
    t('hm.m.feb'),
    t('hm.m.mar'),
    t('hm.m.apr'),
    t('hm.m.may'),
    t('hm.m.jun'),
    t('hm.m.jul'),
    t('hm.m.aug'),
    t('hm.m.sep'),
    t('hm.m.oct'),
    t('hm.m.nov'),
    t('hm.m.dec')
  ]);


  function toIsoDate(d: Date): string {
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${day}`;
  }

  let countsByDate = $derived.by(() => {
    const map: Record<string, number> = {};
    for (const item of entries) {
      if (!item.downloaded_at) continue;
      const datePart = item.downloaded_at.split(',')[0]?.trim();
      const parts = datePart?.split('/');
      if (parts && parts.length === 3) {
        const [dd, mm, yyyy] = parts;
        const iso = `${yyyy}-${mm.padStart(2, '0')}-${dd.padStart(2, '0')}`;
        map[iso] = (map[iso] ?? 0) + 1;
      }
    }
    return map;
  });

  let calendarData = $derived.by(() => {
    const today = new Date();
    today.setHours(0, 0, 0, 0);
    const todayIso = toIsoDate(today);

    const startDate = new Date(today);
    startDate.setDate(today.getDate() - (rangeDays - 1));

    const gridStart = new Date(startDate);
    gridStart.setDate(startDate.getDate() - gridStart.getDay());

    type DayCell = {
      iso: string;
      count: number;
      inRange: boolean;
      isToday: boolean;
      month: number;
    };

    const weeks: DayCell[][] = [];
    const cursor = new Date(gridStart);

    while (cursor <= today) {
      const week: DayCell[] = [];
      for (let d = 0; d < 7; d++) {
        const iso = toIsoDate(cursor);
        const inRange = cursor >= startDate && cursor <= today;
        week.push({
          iso,
          count: inRange ? (countsByDate[iso] ?? 0) : 0,
          inRange,
          isToday: iso === todayIso,
          month: cursor.getMonth()
        });
        cursor.setDate(cursor.getDate() + 1);
      }
      weeks.push(week);
    }

    const monthLabels: { col: number; label: string }[] = [];
    let lastMonth = -1;
    weeks.forEach((w, idx) => {
      const firstValid = w.find((c) => c.inRange) ?? w[0];
      if (firstValid && firstValid.month !== lastMonth) {
        monthLabels.push({ col: idx, label: MONTHS[firstValid.month] });
        lastMonth = firstValid.month;
      }
    });

    let totalInRange = 0;
    let activeDays = 0;
    for (const w of weeks) {
      for (const c of w) {
        if (c.inRange) {
          totalInRange += c.count;
          if (c.count > 0) activeDays++;
        }
      }
    }

    let streak = 0;
    const check = new Date(today);
    if ((countsByDate[toIsoDate(check)] ?? 0) === 0) {
      check.setDate(check.getDate() - 1);
    }
    while ((countsByDate[toIsoDate(check)] ?? 0) > 0) {
      streak++;
      check.setDate(check.getDate() - 1);
    }

    return { weeks, monthLabels, totalInRange, activeDays, streak, todayIso };
  });

  function getLevelClass(count: number): string {
    if (count <= 0) return 'lv-0';
    if (count === 1) return 'lv-1';
    if (count === 2) return 'lv-2';
    if (count <= 4) return 'lv-3';
    if (count <= 7) return 'lv-4';
    return 'lv-5';
  }

  function formatDisplayDate(iso: string): string {
    const parts = iso.split('-');
    if (parts.length !== 3) return iso;
    const [yyyy, mm, dd] = parts;
    const lang = (i18n.code || 'en').toLowerCase();
    return lang.startsWith('en') ? `${mm}-${dd}-${yyyy}` : `${dd}-${mm}-${yyyy}`;
  }



  let activeInfo = $derived.by(() => {
    const raw = hoveredCell ?? {
      dateStr: calendarData.todayIso,
      count: countsByDate[calendarData.todayIso] ?? 0
    };
    return {
      dateStr: formatDisplayDate(raw.dateStr),
      count: raw.count
    };
  });

</script>

<div class="heatmap-card">
  <div class="hm-left">
    <div class="hm-top">
      <div class="hm-hover-readout">
        <span class="hm-date">{activeInfo.dateStr}</span>
        <span class="hm-dot">•</span>
        <span class="hm-count">
          {activeInfo.count === 0
            ? t('hm.no_downloads')
            : `${activeInfo.count} ${activeInfo.count === 1 ? t('hm.one_download') : t('hm.many_downloads')}`}
        </span>
      </div>

      <div class="hm-range-tabs">
        <button
          type="button"
          class:active={rangeDays === 30}
          onclick={() => (rangeDays = 30)}
        >
          30 {t('hm.days')}
        </button>
        <button
          type="button"
          class:active={rangeDays === 90}
          onclick={() => (rangeDays = 90)}
        >
          90 {t('hm.days')}
        </button>
        <button
          type="button"
          class:active={rangeDays === 365}
          onclick={() => (rangeDays = 365)}
        >
          365 {t('hm.days')}
        </button>
      </div>
    </div>

    <div class="hm-grid-scroll">
      <div class="hm-months" style="grid-template-columns: repeat({calendarData.weeks.length}, 10.9px);">

        {#each calendarData.monthLabels as m}
          <span style="grid-column: {m.col + 1};">{m.label}</span>
        {/each}
      </div>

      <div class="hm-weeks">
        {#each calendarData.weeks as week, wIdx (wIdx)}
          <div class="hm-col">
            {#each week as cell (cell.iso)}
              {#if cell.inRange}
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <div
                  class="hm-cell {getLevelClass(cell.count)}"
                  class:today={cell.isToday}
                  onmouseenter={() => (hoveredCell = { dateStr: cell.iso, count: cell.count })}
                  onmouseleave={() => (hoveredCell = null)}
                ></div>
              {:else}
                <div class="hm-cell empty"></div>
              {/if}
            {/each}
          </div>
        {/each}
      </div>
    </div>

    <div class="hm-legend">
      <span>{t('hm.less')}</span>
      <span class="leg-item"><i class="hm-cell lv-0"></i> 0</span>
      <span class="leg-item"><i class="hm-cell lv-1"></i> 1</span>
      <span class="leg-item"><i class="hm-cell lv-2"></i> 2</span>
      <span class="leg-item"><i class="hm-cell lv-3"></i> 3–4</span>
      <span class="leg-item"><i class="hm-cell lv-4"></i> 5–7</span>
      <span class="leg-item"><i class="hm-cell lv-5"></i> 8+</span>
      <span>{t('hm.more')}</span>
    </div>
  </div>

  <div class="hm-stats">
    <div class="stat-block">
      <div class="stat-num">{calendarData.totalInRange}</div>
      <div class="stat-lbl">{t('hm.in_range')}</div>
    </div>
    <div class="stat-block">
      <div class="stat-num">{calendarData.activeDays}</div>
      <div class="stat-lbl">{t('hm.active_days')}</div>
    </div>
    <div class="stat-block">
      <div class="stat-num">{calendarData.streak}</div>
      <div class="stat-lbl">{t('hm.streak')}</div>
    </div>
  </div>
</div>
<style>
  .heatmap-card {
    display: flex;
    background: #141416;
    border: 1px solid #27272a;
    border-radius: 9px;
    padding: 9px 12px;
    margin-bottom: 10px;
    gap: 12px;
    font-family: inherit;
    color: #f4f4f5;
  }

  .hm-left {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .hm-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .hm-hover-readout {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 10.5px;
    color: #a1a1aa;
    display: flex;
    align-items: center;
    gap: 5px;
  }

  .hm-dot {
    color: #52525b;
  }

  .hm-range-tabs {
    display: inline-flex;
    background: #111113;
    border: 1px solid #27272a;
    border-radius: 6px;
    padding: 1.5px;
    gap: 2px;
  }

  .hm-range-tabs button {
    border: none;
    background: transparent;
    padding: 2px 7px;
    font-size: 10.5px;
    font-weight: 500;
    color: #a1a1aa;
    border-radius: 5px;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .hm-range-tabs button:hover {
    color: #f4f4f5;
  }

  .hm-range-tabs button.active {
    background: #222226;
    color: #f4f4f5;
    font-weight: 600;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.45);
  }

  .hm-grid-scroll {
    overflow-x: auto;
    padding: 1px 0 2px 16px;
    color-scheme: dark;
  }

  .hm-months {
    display: grid;
    gap: 2px;
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 9px;
    color: #71717a;
    margin-bottom: 2px;
    height: 11px;
  }

  .hm-weeks {
    display: flex;
    gap: 2px;
  }

  .hm-col {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .hm-cell {
    width: 10.9px;
    height: 10px;
    border-radius: 2px;
    transition: transform 0.12s ease, box-shadow 0.12s ease, filter 0.12s ease;
    box-sizing: border-box;
    display: inline-block;
  }


  .hm-cell:not(.empty):hover {
    transform: scale(1.45);
    z-index: 5;
    filter: brightness(1.18);
    box-shadow: 0 0 8px rgba(56, 189, 248, 0.75);
    outline: 1.2px solid #38bdf8;
    cursor: pointer;
  }

  .hm-cell.empty {
    background: transparent;
  }

  .hm-cell.lv-0 {
    background: #1e1e22;
  }

  .hm-cell.lv-1 {
    background: #2f4538;
  }

  .hm-cell.lv-2 {
    background: #52796f;
  }

  .hm-cell.lv-3 {
    background: #e07a3f;
  }

  .hm-cell.lv-4 {
    background: #f59e0b;
  }

  .hm-cell.lv-5 {
    background: #fde047;
  }

  .hm-cell.today {
    outline: 1.2px solid #38bdf8;
    outline-offset: 1px;
  }

  .hm-legend {
    display: flex;
    align-items: center;
    gap: 6px;
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 9.5px;
    color: #71717a;
    flex-wrap: wrap;
  }

  .leg-item {
    display: inline-flex;
    align-items: center;
    gap: 3px;
  }

  .hm-stats {
    width: 105px;
    flex-shrink: 0;
    border-left: 1px solid #27272a;
    padding-left: 12px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 6px;
  }

  .stat-num {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 14px;
    font-weight: 700;
    color: #f4f4f5;
    line-height: 1.1;
  }

  .stat-lbl {
    font-size: 10px;
    color: #71717a;
    margin-top: 1px;
  }
</style>
