import { useMemo, useContext } from 'preact/hooks';
import { useCurrentActivity, useTodayStats, useTrackingStatus, useVisibleActivities } from '../hooks/useTracking';
import { formatDuration, getCategoryColor } from '../types';
import type { AppUsageStat, CategoryStat } from '../types';
import { NavigationContext } from '../app';

// ASCII Progress Bar Component
function AsciiBar({ value, max, width = 12, filled = '\u2588', empty = '\u2591' }: {
  value: number;
  max: number;
  width?: number;
  filled?: string;
  empty?: string;
}) {
  const percentage = max > 0 ? Math.min(value / max, 1) : 0;
  const filledCount = Math.round(percentage * width);
  const emptyCount = width - filledCount;
  
  return (
    <span class="ascii-bar">
      <span class="ascii-bar-filled">{filled.repeat(filledCount)}</span>
      {empty.repeat(emptyCount)}
    </span>
  );
}

// Minimal App Row
function AppRow({ app, index, maxActive, onClick }: {
  app: AppUsageStat;
  index: number;
  maxActive: number;
  onClick: () => void;
}) {
  const color = getCategoryColor(app.category);
  
  return (
    <div 
      onClick={onClick}
      style={{
        display: 'grid',
        gridTemplateColumns: '24px 1fr 80px 100px',
        gap: 'var(--space-sm)',
        padding: 'var(--space-sm) 0',
        borderBottom: '1px solid var(--border)',
        fontSize: '12px',
        cursor: 'pointer',
        alignItems: 'center',
      }}
      onMouseOver={(e) => (e.currentTarget.style.background = 'var(--bg-tertiary)')}
      onMouseOut={(e) => (e.currentTarget.style.background = 'transparent')}
    >
      <span style={{ 
        color: index < 3 ? 'var(--accent)' : 'var(--text-muted)',
        fontWeight: index < 3 ? 600 : 400,
      }}>
        {(index + 1).toString().padStart(2, ' ')}.
      </span>
      <span style={{ 
        overflow: 'hidden',
        textOverflow: 'ellipsis',
        whiteSpace: 'nowrap',
        display: 'flex',
        alignItems: 'center',
        gap: '6px',
      }}>
        <span style={{
          width: '8px',
          height: '8px',
          borderRadius: '2px',
          background: color,
          flexShrink: 0,
        }} />
        {app.app_name}
      </span>
      <span style={{ 
        color: 'var(--text-secondary)',
        fontVariantNumeric: 'tabular-nums',
        textAlign: 'right',
      }}>
        {formatDuration(app.active_seconds)}
      </span>
      <AsciiBar value={app.active_seconds} max={maxActive} width={10} />
    </div>
  );
}

// Category Row
function CategoryRow({ cat, total }: { cat: CategoryStat; total: number }) {
  const percentage = total > 0 ? Math.round((cat.active_seconds / total) * 100) : 0;
  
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
        background: cat.color,
      }} />
      <span style={{ textTransform: 'capitalize' }}>{cat.category}</span>
      <span style={{ 
        color: 'var(--text-secondary)',
        fontVariantNumeric: 'tabular-nums',
        textAlign: 'right',
      }}>
        {formatDuration(cat.active_seconds)}
      </span>
      <span style={{ 
        color: 'var(--text-muted)',
        textAlign: 'right',
      }}>
        {percentage}%
      </span>
    </div>
  );
}

// Hourly Activity Mini Chart
function HourlyMiniChart() {
  const currentHour = new Date().getHours();
  
  // Generate simple hourly representation
  const hours = useMemo(() => {
    const data: { hour: number; active: boolean }[] = [];
    for (let h = 6; h <= 22; h++) {
      data.push({ 
        hour: h, 
        active: h <= currentHour && h >= 9 // Simplified: assume activity during work hours
      });
    }
    return data;
  }, [currentHour]);

  return (
    <div style={{ 
      display: 'flex', 
      gap: '2px',
      alignItems: 'flex-end',
      height: '20px',
    }}>
      {hours.map(h => (
        <div
          key={h.hour}
          style={{
            width: '8px',
            height: h.active ? '100%' : '4px',
            background: h.hour === currentHour 
              ? 'var(--accent)' 
              : h.active 
                ? 'var(--bg-active)' 
                : 'var(--border)',
            borderRadius: '2px',
          }}
          title={`${h.hour}:00`}
        />
      ))}
    </div>
  );
}

export function Dashboard() {
  const { activity } = useCurrentActivity();
  const { stats } = useTodayStats();
  const { isTracking } = useTrackingStatus();
  const { activities: visibleActivities } = useVisibleActivities();
  const { openAppDetail } = useContext(NavigationContext);

  // Productivity score
  const productivityScore = useMemo(() => {
    if (!stats?.categories || stats.active_seconds === 0) return 0;
    const productiveCategories = ['development', 'productivity', 'work'];
    const productiveTime = stats.categories
      .filter(c => productiveCategories.includes(c.category.toLowerCase()))
      .reduce((sum, c) => sum + c.active_seconds, 0);
    return Math.round((productiveTime / stats.active_seconds) * 100);
  }, [stats]);

  const maxActiveSeconds = useMemo(() => {
    if (!stats?.top_apps.length) return 0;
    return Math.max(...stats.top_apps.map(a => a.active_seconds));
  }, [stats?.top_apps]);

  const dateStr = new Date().toLocaleDateString('de-DE', { 
    weekday: 'long', 
    day: 'numeric', 
    month: 'long' 
  });

  return (
    <div>
      {/* Header */}
      <div class="page-header">
        <h1 class="page-title">
          dashboard
          {isTracking && (
            <span style={{ 
              color: 'var(--accent)',
              fontSize: '12px',
              fontWeight: 400,
            }}>
              [live]
            </span>
          )}
        </h1>
        <span style={{ fontSize: '12px', color: 'var(--text-muted)' }}>
          {dateStr}
        </span>
      </div>

      {/* Stats Summary */}
      <div class="card" style={{ marginBottom: 'var(--space-md)' }}>
        <div style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(4, 1fr)',
          gap: 'var(--space-lg)',
        }}>
          {/* Active Time */}
          <div>
            <div class="stat-label">aktive zeit</div>
            <div class="stat-value mono-accent">
              {formatDuration(stats?.active_seconds || 0)}
            </div>
            {(stats?.visible_seconds || 0) > 0 && (
              <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginTop: '2px' }}>
                +{formatDuration(stats?.visible_seconds || 0)} sichtbar
              </div>
            )}
          </div>

          {/* Productivity */}
          <div>
            <div class="stat-label">produktivitat</div>
            <div class="stat-value" style={{ 
              color: productivityScore >= 60 ? 'var(--accent)' : 'var(--text-primary)' 
            }}>
              {productivityScore}%
            </div>
            <div style={{ marginTop: '4px' }}>
              <AsciiBar value={productivityScore} max={100} width={10} />
            </div>
          </div>

          {/* Apps Used */}
          <div>
            <div class="stat-label">apps heute</div>
            <div class="stat-value">
              {stats?.top_apps.filter(a => a.active_seconds > 0).length || 0}
            </div>
          </div>

          {/* Activity */}
          <div>
            <div class="stat-label">aktivitat</div>
            <div style={{ marginTop: '8px' }}>
              <HourlyMiniChart />
            </div>
          </div>
        </div>
      </div>

      {/* Main Content Grid */}
      <div class="grid grid-2" style={{ gap: 'var(--space-md)' }}>
        {/* Current Activity */}
        <div class="card">
          <div class="card-header">
            <span class="card-title">aktiv</span>
            {activity && isTracking && (
              <span style={{
                width: '6px',
                height: '6px',
                borderRadius: '50%',
                background: 'var(--accent)',
                boxShadow: '0 0 6px var(--accent)',
              }} />
            )}
          </div>
          
          {activity ? (
            <div 
              onClick={() => openAppDetail(activity.app_name)}
              style={{ cursor: 'pointer' }}
            >
              <div style={{
                display: 'flex',
                alignItems: 'center',
                gap: 'var(--space-sm)',
                marginBottom: 'var(--space-sm)',
              }}>
                <span style={{ color: 'var(--accent)' }}>{'>'}</span>
                <span style={{ fontWeight: 600, fontSize: '14px' }}>
                  {activity.app_name}
                </span>
                <span style={{ 
                  marginLeft: 'auto',
                  color: 'var(--accent)',
                  fontSize: '16px',
                  fontWeight: 700,
                  fontVariantNumeric: 'tabular-nums',
                }}>
                  {formatDuration(activity.duration_seconds)}
                </span>
              </div>
              <div style={{
                color: 'var(--text-muted)',
                fontSize: '12px',
                paddingLeft: '18px',
                overflow: 'hidden',
                textOverflow: 'ellipsis',
                whiteSpace: 'nowrap',
              }}>
                {activity.domain || activity.window_title}
              </div>
            </div>
          ) : (
            <div class="empty-state" style={{ padding: 'var(--space-md)' }}>
              keine aktive anwendung
            </div>
          )}

          {/* Visible Windows */}
          {visibleActivities.length > 0 && (
            <>
              <div style={{ 
                borderTop: '1px solid var(--border)',
                marginTop: 'var(--space-md)',
                paddingTop: 'var(--space-sm)',
              }}>
                <div style={{ 
                  fontSize: '10px', 
                  color: 'var(--text-muted)',
                  textTransform: 'uppercase',
                  letterSpacing: '1px',
                  marginBottom: 'var(--space-xs)',
                }}>
                  sichtbar ({visibleActivities.length})
                </div>
                {visibleActivities.slice(0, 3).map((va, i) => (
                  <div key={i} style={{
                    fontSize: '11px',
                    color: 'var(--text-secondary)',
                    padding: '2px 0',
                    display: 'flex',
                    alignItems: 'center',
                    gap: '6px',
                  }}>
                    <span style={{ color: 'var(--text-muted)' }}>-</span>
                    <span style={{
                      overflow: 'hidden',
                      textOverflow: 'ellipsis',
                      whiteSpace: 'nowrap',
                    }}>
                      {va.domain || va.app_name}
                    </span>
                  </div>
                ))}
                {visibleActivities.length > 3 && (
                  <div style={{ 
                    fontSize: '11px', 
                    color: 'var(--text-muted)',
                    paddingLeft: '14px',
                  }}>
                    +{visibleActivities.length - 3} mehr
                  </div>
                )}
              </div>
            </>
          )}
        </div>

        {/* Categories */}
        <div class="card">
          <div class="card-header">
            <span class="card-title">kategorien</span>
          </div>
          {stats?.categories && stats.categories.length > 0 ? (
            <div>
              {stats.categories.slice(0, 5).map((cat) => (
                <CategoryRow 
                  key={cat.category} 
                  cat={cat} 
                  total={stats.active_seconds} 
                />
              ))}
            </div>
          ) : (
            <div class="empty-state" style={{ padding: 'var(--space-md)' }}>
              keine daten
            </div>
          )}
        </div>
      </div>

      {/* Top Apps */}
      <div class="card" style={{ marginTop: 'var(--space-md)' }}>
        <div class="card-header">
          <span class="card-title">top apps</span>
          <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
            heute
          </span>
        </div>
        {stats?.top_apps && stats.top_apps.length > 0 ? (
          <div>
            {stats.top_apps.slice(0, 8).map((app, i) => (
              <AppRow 
                key={app.app_name}
                app={app}
                index={i}
                maxActive={maxActiveSeconds}
                onClick={() => openAppDetail(app.app_name)}
              />
            ))}
          </div>
        ) : (
          <div class="empty-state">keine daten</div>
        )}
      </div>
    </div>
  );
}
