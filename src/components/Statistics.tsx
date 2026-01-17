import { useState, useMemo } from 'preact/hooks';
import { usePeriodStats } from '../hooks/useTracking';
import { formatDuration, getCategoryColor } from '../types';
import { UsageChart } from './UsageChart';

type Period = 'week' | 'month' | 'year';

function getDateRange(period: Period): { start: string; end: string } {
  const end = new Date();
  const start = new Date();
  
  if (period === 'week') {
    start.setDate(start.getDate() - 7);
  } else if (period === 'month') {
    start.setDate(start.getDate() - 30);
  } else {
    start.setDate(start.getDate() - 365);
  }
  
  return {
    start: start.toISOString().split('T')[0],
    end: end.toISOString().split('T')[0],
  };
}

// ASCII Progress Bar
function AsciiBar({ value, max, width = 12 }: { value: number; max: number; width?: number }) {
  const percentage = max > 0 ? Math.min(value / max, 1) : 0;
  const filledCount = Math.round(percentage * width);
  const emptyCount = width - filledCount;
  
  return (
    <span style={{ fontFamily: 'var(--font-mono)', letterSpacing: '-1px' }}>
      <span style={{ color: 'var(--accent)' }}>{'\u2588'.repeat(filledCount)}</span>
      <span style={{ color: 'var(--border-light)' }}>{'\u2591'.repeat(emptyCount)}</span>
    </span>
  );
}

// Stat Card (minimal)
function StatCard({ label, value, subValue, trend }: {
  label: string;
  value: string;
  subValue?: string;
  trend?: number;
}) {
  return (
    <div>
      <div class="stat-label">{label}</div>
      <div class="stat-value" style={{ fontSize: '20px', marginTop: '4px' }}>
        {value}
      </div>
      {subValue && (
        <div style={{ 
          fontSize: '11px', 
          color: 'var(--text-muted)',
          marginTop: '2px',
          display: 'flex',
          alignItems: 'center',
          gap: '6px',
        }}>
          {subValue}
          {trend !== undefined && trend !== 0 && (
            <span style={{ 
              color: trend > 0 ? 'var(--accent-red)' : 'var(--accent)',
            }}>
              {trend > 0 ? '+' : ''}{trend}%
            </span>
          )}
        </div>
      )}
    </div>
  );
}

// App Row with progress bar
function AppRow({ app, index, maxActive, previousActive }: {
  app: { app_name: string; active: number; visible: number; category: string };
  index: number;
  maxActive: number;
  previousActive: number;
}) {
  const trend = previousActive > 0 ? Math.round(((app.active - previousActive) / previousActive) * 100) : 0;
  const color = getCategoryColor(app.category);

  return (
    <div style={{ 
      display: 'grid',
      gridTemplateColumns: '24px 8px 1fr 80px 100px',
      gap: 'var(--space-sm)',
      padding: 'var(--space-sm) 0',
      borderBottom: '1px solid var(--border)',
      fontSize: '12px',
      alignItems: 'center',
    }}>
      <span style={{ 
        color: index < 3 ? 'var(--accent)' : 'var(--text-muted)',
        fontWeight: index < 3 ? 600 : 400,
      }}>
        {(index + 1).toString().padStart(2, ' ')}.
      </span>
      <span style={{
        width: '8px',
        height: '8px',
        borderRadius: '2px',
        background: color,
      }} />
      <span style={{
        overflow: 'hidden',
        textOverflow: 'ellipsis',
        whiteSpace: 'nowrap',
      }}>
        {app.app_name}
      </span>
      <span style={{ 
        textAlign: 'right',
        fontVariantNumeric: 'tabular-nums',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'flex-end',
        gap: '6px',
      }}>
        {formatDuration(app.active)}
        {trend !== 0 && (
          <span style={{ 
            fontSize: '10px',
            color: trend > 0 ? 'var(--accent-red)' : 'var(--accent)',
          }}>
            {trend > 0 ? '+' : ''}{trend}%
          </span>
        )}
      </span>
      <AsciiBar value={app.active} max={maxActive} width={10} />
    </div>
  );
}

// Weekday Heatmap (minimal)
function WeekdayHeatmap({ stats }: { stats: any[] }) {
  const weekdays = ['mo', 'di', 'mi', 'do', 'fr', 'sa', 'so'];
  
  const byWeekday = useMemo(() => {
    const data: number[] = new Array(7).fill(0);
    const counts: number[] = new Array(7).fill(0);
    
    stats.forEach(s => {
      const date = new Date(s.date);
      const day = (date.getDay() + 6) % 7;
      data[day] += s.active_seconds;
      counts[day]++;
    });
    
    return data.map((total, i) => counts[i] > 0 ? total / counts[i] : 0);
  }, [stats]);
  
  const maxValue = Math.max(...byWeekday, 1);

  return (
    <div style={{ display: 'flex', gap: 'var(--space-sm)' }}>
      {weekdays.map((day, i) => {
        const intensity = byWeekday[i] / maxValue;
        const hours = Math.round(byWeekday[i] / 3600);
        return (
          <div key={day} style={{ textAlign: 'center' }}>
            <div style={{
              width: '32px',
              height: '32px',
              borderRadius: 'var(--radius-sm)',
              background: `rgba(34, 197, 94, ${0.1 + intensity * 0.6})`,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              marginBottom: '4px',
              fontSize: '10px',
              fontWeight: 500,
              color: intensity > 0.4 ? 'var(--text-primary)' : 'var(--text-muted)',
            }}>
              {hours > 0 ? `${hours}h` : '-'}
            </div>
            <span style={{ fontSize: '10px', color: 'var(--text-muted)' }}>{day}</span>
          </div>
        );
      })}
    </div>
  );
}

// Category row
function CategoryRow({ cat, total }: { 
  cat: { category: string; active: number; visible: number }; 
  total: number 
}) {
  const pct = total > 0 ? Math.round((cat.active / total) * 100) : 0;
  
  return (
    <div style={{
      display: 'grid',
      gridTemplateColumns: '10px 1fr 80px 50px',
      gap: 'var(--space-sm)',
      padding: 'var(--space-xs) 0',
      fontSize: '12px',
      alignItems: 'center',
    }}>
      <span style={{
        width: '8px',
        height: '8px',
        borderRadius: '2px',
        background: getCategoryColor(cat.category),
      }} />
      <span style={{ textTransform: 'capitalize' }}>{cat.category}</span>
      <span style={{ 
        textAlign: 'right',
        fontVariantNumeric: 'tabular-nums',
      }}>
        {formatDuration(cat.active)}
      </span>
      <span style={{ 
        textAlign: 'right',
        color: 'var(--text-muted)',
      }}>
        {pct}%
      </span>
    </div>
  );
}

export function Statistics() {
  const [period, setPeriod] = useState<Period>('week');
  
  const { start, end } = useMemo(() => getDateRange(period), [period]);
  const { stats, loading } = usePeriodStats(start, end);
  
  // Previous period for comparison
  const { start: prevStart, end: prevEnd } = useMemo(() => {
    const s = new Date(start);
    const e = new Date(end);
    const diff = e.getTime() - s.getTime();
    const ps = new Date(s.getTime() - diff);
    return {
      start: ps.toISOString().split('T')[0],
      end: new Date(s.getTime() - 86400000).toISOString().split('T')[0],
    };
  }, [start, end]);
  const { stats: previousStats } = usePeriodStats(prevStart, prevEnd);

  // Aggregate stats
  const appStats = useMemo(() => {
    const map = new Map<string, { active: number; visible: number; category: string }>();
    for (const stat of stats) {
      const existing = map.get(stat.app_name);
      if (existing) {
        existing.active += stat.active_seconds;
        existing.visible += stat.visible_seconds;
      } else {
        map.set(stat.app_name, { 
          active: stat.active_seconds, 
          visible: stat.visible_seconds,
          category: stat.category || 'uncategorized' 
        });
      }
    }
    return Array.from(map.entries())
      .map(([app_name, data]) => ({ app_name, ...data }))
      .sort((a, b) => b.active - a.active);
  }, [stats]);

  const previousAppStats = useMemo(() => {
    const map = new Map<string, number>();
    for (const stat of previousStats) {
      map.set(stat.app_name, (map.get(stat.app_name) || 0) + stat.active_seconds);
    }
    return map;
  }, [previousStats]);

  // Category stats
  const categoryStats = useMemo(() => {
    const map = new Map<string, { active: number; visible: number }>();
    for (const stat of stats) {
      const cat = stat.category || 'uncategorized';
      const existing = map.get(cat);
      if (existing) {
        existing.active += stat.active_seconds;
        existing.visible += stat.visible_seconds;
      } else {
        map.set(cat, { active: stat.active_seconds, visible: stat.visible_seconds });
      }
    }
    return Array.from(map.entries())
      .map(([category, data]) => ({ category, ...data }))
      .sort((a, b) => b.active - a.active);
  }, [stats]);

  // Totals
  const totalActiveTime = useMemo(() => stats.reduce((acc, s) => acc + s.active_seconds, 0), [stats]);
  const totalVisibleTime = useMemo(() => stats.reduce((acc, s) => acc + s.visible_seconds, 0), [stats]);
  const previousTotalActive = useMemo(() => previousStats.reduce((acc, s) => acc + s.active_seconds, 0), [previousStats]);
  const totalTrend = previousTotalActive > 0 ? Math.round(((totalActiveTime - previousTotalActive) / previousTotalActive) * 100) : 0;

  const days = period === 'week' ? 7 : period === 'month' ? 30 : 365;
  const dailyAverage = Math.round(totalActiveTime / days);
  const previousDailyAvg = Math.round(previousTotalActive / days);
  const avgTrend = previousDailyAvg > 0 ? Math.round(((dailyAverage - previousDailyAvg) / previousDailyAvg) * 100) : 0;

  // Productivity score
  const productivityScore = useMemo(() => {
    if (totalActiveTime === 0) return 0;
    const productive = ['development', 'productivity', 'work'];
    const prodTime = categoryStats
      .filter(c => productive.includes(c.category.toLowerCase()))
      .reduce((sum, c) => sum + c.active, 0);
    return Math.round((prodTime / totalActiveTime) * 100);
  }, [categoryStats, totalActiveTime]);

  const periodLabels = { week: '7 tage', month: '30 tage', year: '1 jahr' };

  return (
    <div>
      {/* Header */}
      <div class="page-header">
        <h1 class="page-title">statistiken</h1>
        <div style={{ display: 'flex', gap: '4px' }}>
          {(['week', 'month', 'year'] as Period[]).map(p => (
            <button
              key={p}
              onClick={() => setPeriod(p)}
              class={`btn ${period === p ? 'btn-primary' : ''}`}
              style={{ fontSize: '11px', padding: '4px 10px' }}
            >
              {periodLabels[p]}
            </button>
          ))}
        </div>
      </div>

      {loading ? (
        <div class="loading"><div class="spinner" /></div>
      ) : (
        <>
          {/* Summary Stats */}
          <div class="card" style={{ marginBottom: 'var(--space-md)' }}>
            <div style={{
              display: 'grid',
              gridTemplateColumns: 'repeat(4, 1fr)',
              gap: 'var(--space-lg)',
            }}>
              <StatCard 
                label="aktive zeit" 
                value={formatDuration(totalActiveTime)}
                subValue={totalVisibleTime > 0 ? `+${formatDuration(totalVisibleTime)} sichtbar` : periodLabels[period]}
                trend={totalTrend}
              />
              <StatCard 
                label="taglich" 
                value={formatDuration(dailyAverage)}
                subValue="durchschnitt"
                trend={avgTrend}
              />
              <StatCard 
                label="produktivitat" 
                value={`${productivityScore}%`}
                subValue={productivityScore >= 60 ? 'gut' : 'ausbaufahig'}
              />
              <StatCard 
                label="apps" 
                value={`${appStats.length}`}
                subValue="aktiv"
              />
            </div>
          </div>

          {/* Chart */}
          <div class="card" style={{ marginBottom: 'var(--space-md)' }}>
            <div class="card-header">
              <span class="card-title">verlauf</span>
            </div>
            <UsageChart stats={stats} startDate={start} endDate={end} />
          </div>

          {/* Weekday & Productivity */}
          <div class="grid grid-2" style={{ marginBottom: 'var(--space-md)' }}>
            <div class="card">
              <div class="card-header">
                <span class="card-title">wochentage</span>
              </div>
              <WeekdayHeatmap stats={stats} />
            </div>
            
            <div class="card">
              <div class="card-header">
                <span class="card-title">produktivitat</span>
              </div>
              <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-lg)' }}>
                <div style={{ 
                  fontSize: '32px', 
                  fontWeight: 700,
                  color: productivityScore >= 60 ? 'var(--accent)' : 'var(--text-primary)',
                }}>
                  {productivityScore}%
                </div>
                <div>
                  <AsciiBar value={productivityScore} max={100} width={16} />
                  <div style={{ 
                    fontSize: '11px', 
                    color: 'var(--text-muted)',
                    marginTop: '4px',
                  }}>
                    {productivityScore >= 70 
                      ? 'sehr gut'
                      : productivityScore >= 50 
                      ? 'gut, raum zur verbesserung'
                      : 'fokus auf produktive apps'}
                  </div>
                </div>
              </div>
            </div>
          </div>

          {/* Apps & Categories */}
          <div class="grid grid-2">
            {/* Top Apps */}
            <div class="card">
              <div class="card-header">
                <span class="card-title">top 10 apps</span>
              </div>
              {appStats.slice(0, 10).map((app, i) => (
                <AppRow 
                  key={app.app_name}
                  app={app}
                  index={i}
                  maxActive={appStats[0]?.active || 1}
                  previousActive={previousAppStats.get(app.app_name) || 0}
                />
              ))}
              {appStats.length === 0 && (
                <div class="empty-state">keine daten</div>
              )}
            </div>

            {/* Categories */}
            <div class="card">
              <div class="card-header">
                <span class="card-title">kategorien</span>
              </div>
              {categoryStats.map(cat => (
                <CategoryRow key={cat.category} cat={cat} total={totalActiveTime} />
              ))}
              {categoryStats.length === 0 && (
                <div class="empty-state">keine daten</div>
              )}
            </div>
          </div>
        </>
      )}
    </div>
  );
}
