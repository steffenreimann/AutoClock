import { useState, useMemo } from 'preact/hooks';
import { useAppDetailStats } from '../hooks/useTracking';
import { formatDuration, getCategoryColor } from '../types';

type Period = 'today' | 'week' | 'month' | 'all';

function getDateRange(period: Period): { start: string; end: string } {
  const end = new Date();
  const start = new Date();
  
  if (period === 'today') {
    // Today only
  } else if (period === 'week') {
    start.setDate(start.getDate() - 7);
  } else if (period === 'month') {
    start.setDate(start.getDate() - 30);
  } else {
    start.setFullYear(start.getFullYear() - 10);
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

// Hourly activity bars
function HourlyActivityBars({ hourlyUsage }: { hourlyUsage: number[] }) {
  const maxValue = Math.max(...hourlyUsage, 1);

  return (
    <div style={{ display: 'flex', gap: '2px', alignItems: 'flex-end', height: '60px' }}>
      {hourlyUsage.map((value, hour) => {
        const height = maxValue > 0 ? Math.max(3, (value / maxValue) * 55) : 3;
        const isActive = value > 0;
        
        return (
          <div 
            key={hour}
            title={`${hour}:00 - ${formatDuration(value)}`}
            style={{
              flex: 1,
              height: `${height}px`,
              background: isActive ? 'var(--accent)' : 'var(--border)',
              borderRadius: '2px',
              transition: 'height 0.2s ease',
            }}
          />
        );
      })}
    </div>
  );
}

// Daily usage chart
function DailyUsageChart({ dailyUsage }: { dailyUsage: { date: string; active_seconds: number; visible_seconds: number }[] }) {
  if (dailyUsage.length === 0) return null;
  
  const maxValue = Math.max(...dailyUsage.map(d => d.active_seconds + d.visible_seconds), 1);

  return (
    <div style={{ display: 'flex', gap: '2px', alignItems: 'flex-end', height: '80px' }}>
      {dailyUsage.map((day) => {
        const activeHeight = maxValue > 0 ? ((day.active_seconds) / maxValue) * 70 : 0;
        const date = new Date(day.date);
        const dayName = date.toLocaleDateString('de-DE', { weekday: 'narrow' });
        
        return (
          <div 
            key={day.date}
            style={{ flex: 1, display: 'flex', flexDirection: 'column', alignItems: 'center', gap: '4px' }}
          >
            <div 
              title={`${day.date}: ${formatDuration(day.active_seconds)}`}
              style={{
                width: '100%',
                height: `${Math.max(3, activeHeight)}px`,
                background: 'var(--accent)',
                borderRadius: '2px',
              }}
            />
            <span style={{ fontSize: '9px', color: 'var(--text-muted)' }}>{dayName}</span>
          </div>
        );
      })}
    </div>
  );
}

interface AppDetailProps {
  appName: string;
  onBack: () => void;
}

export function AppDetail({ appName, onBack }: AppDetailProps) {
  const [period, setPeriod] = useState<Period>('week');
  
  const { start, end } = useMemo(() => getDateRange(period), [period]);
  const { stats, loading } = useAppDetailStats(appName, start, end);

  const categoryColor = stats ? getCategoryColor(stats.category) : '#525252';
  const periodLabels = { today: 'heute', week: '7 tage', month: '30 tage', all: 'alle' };

  return (
    <div>
      {/* Header */}
      <div style={{ 
        display: 'flex', 
        alignItems: 'center', 
        gap: 'var(--space-md)', 
        marginBottom: 'var(--space-lg)' 
      }}>
        <button
          onClick={onBack}
          class="btn btn-ghost"
          style={{ padding: '6px 10px' }}
        >
          {'<'} back
        </button>
        <div style={{ flex: 1 }}>
          <h1 class="page-title" style={{ marginBottom: '4px' }}>{appName}</h1>
          {stats && (
            <span style={{
              fontSize: '11px',
              padding: '2px 6px',
              borderRadius: 'var(--radius-sm)',
              background: `${categoryColor}22`,
              color: categoryColor,
              textTransform: 'lowercase',
            }}>
              {stats.category}
            </span>
          )}
        </div>
        <div style={{ display: 'flex', gap: '4px' }}>
          {(['today', 'week', 'month', 'all'] as Period[]).map(p => (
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
      ) : stats ? (
        <>
          {/* Stats Overview */}
          <div class="card" style={{ marginBottom: 'var(--space-md)' }}>
            <div style={{
              display: 'grid',
              gridTemplateColumns: 'repeat(4, 1fr)',
              gap: 'var(--space-lg)',
            }}>
              <div>
                <div class="stat-label">aktive zeit</div>
                <div class="stat-value mono-accent" style={{ fontSize: '20px' }}>
                  {formatDuration(stats.active_time)}
                </div>
              </div>
              <div>
                <div class="stat-label">sichtbar</div>
                <div class="stat-value" style={{ fontSize: '20px' }}>
                  {formatDuration(stats.visible_time)}
                </div>
              </div>
              <div>
                <div class="stat-label">sessions</div>
                <div class="stat-value" style={{ fontSize: '20px' }}>
                  {stats.session_count}
                </div>
              </div>
              <div>
                <div class="stat-label">durchschnitt</div>
                <div class="stat-value" style={{ fontSize: '20px' }}>
                  {formatDuration(stats.avg_session_duration)}
                </div>
              </div>
            </div>
          </div>

          {/* Charts */}
          <div class="grid grid-2" style={{ marginBottom: 'var(--space-md)' }}>
            <div class="card">
              <div class="card-header">
                <span class="card-title">stunden</span>
              </div>
              <HourlyActivityBars hourlyUsage={stats.hourly_usage} />
              <div style={{ 
                display: 'flex', 
                justifyContent: 'space-between', 
                marginTop: '6px',
                fontSize: '10px',
                color: 'var(--text-muted)',
              }}>
                <span>00:00</span>
                <span>12:00</span>
                <span>23:00</span>
              </div>
            </div>

            <div class="card">
              <div class="card-header">
                <span class="card-title">tage</span>
              </div>
              {stats.daily_usage.length > 0 ? (
                <DailyUsageChart dailyUsage={stats.daily_usage.slice(-14)} />
              ) : (
                <div class="empty-state">keine daten</div>
              )}
            </div>
          </div>

          {/* Top Windows */}
          <div class="card">
            <div class="card-header">
              <span class="card-title">top fenster</span>
              <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
                {stats.top_windows.length}
              </span>
            </div>
            {stats.top_windows.length > 0 ? (
              <div>
                {stats.top_windows.map((window, i) => (
                  <div key={i} style={{
                    display: 'grid',
                    gridTemplateColumns: '24px 1fr 80px 80px',
                    gap: 'var(--space-sm)',
                    padding: 'var(--space-sm) 0',
                    borderBottom: '1px solid var(--border)',
                    fontSize: '12px',
                    alignItems: 'center',
                  }}>
                    <span style={{
                      color: i < 3 ? 'var(--accent)' : 'var(--text-muted)',
                      fontWeight: i < 3 ? 600 : 400,
                    }}>
                      {(i + 1).toString().padStart(2, ' ')}.
                    </span>
                    <span style={{
                      overflow: 'hidden',
                      textOverflow: 'ellipsis',
                      whiteSpace: 'nowrap',
                    }}>
                      {window.window_title}
                    </span>
                    <span style={{
                      textAlign: 'right',
                      fontVariantNumeric: 'tabular-nums',
                    }}>
                      {formatDuration(window.total_seconds)}
                    </span>
                    <AsciiBar value={window.percentage} max={100} width={8} />
                  </div>
                ))}
              </div>
            ) : (
              <div class="empty-state">keine daten</div>
            )}
          </div>

          {/* Info */}
          <div class="card" style={{ marginTop: 'var(--space-md)' }}>
            <div class="card-header">
              <span class="card-title">info</span>
            </div>
            <div style={{ 
              display: 'grid', 
              gridTemplateColumns: 'repeat(3, 1fr)',
              gap: 'var(--space-md)',
              fontSize: '12px',
            }}>
              <div>
                <span style={{ color: 'var(--text-muted)' }}>erste nutzung</span>
                <div style={{ marginTop: '2px' }}>
                  {new Date(stats.first_used).toLocaleDateString('de-DE')}
                </div>
              </div>
              <div>
                <span style={{ color: 'var(--text-muted)' }}>letzte nutzung</span>
                <div style={{ marginTop: '2px' }}>
                  {new Date(stats.last_used).toLocaleDateString('de-DE')}
                </div>
              </div>
              <div>
                <span style={{ color: 'var(--text-muted)' }}>gesamtzeit</span>
                <div style={{ marginTop: '2px', color: 'var(--accent)' }}>
                  {formatDuration(stats.total_time)}
                </div>
              </div>
            </div>
          </div>
        </>
      ) : (
        <div class="empty-state">
          keine daten fur diese app
        </div>
      )}
    </div>
  );
}
