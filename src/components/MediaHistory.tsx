import { useState, useMemo } from 'preact/hooks';
import { useMediaHistory, useMediaStats } from '../hooks/useTracking';
import { formatDuration, formatTime } from '../types';
import type { MediaHistoryEntry, ArtistStat } from '../types';

type Period = 'today' | 'week' | 'month';

function getDateRange(period: Period): { start: string; end: string } {
  const end = new Date();
  const start = new Date();
  
  if (period === 'week') {
    start.setDate(start.getDate() - 7);
  } else if (period === 'month') {
    start.setDate(start.getDate() - 30);
  }
  
  return {
    start: start.toISOString().split('T')[0],
    end: end.toISOString().split('T')[0],
  };
}

// ASCII Bar
function AsciiBar({ value, max, width = 8 }: { value: number; max: number; width?: number }) {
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

// Artist row
function ArtistRow({ artist, index, maxSeconds }: { artist: ArtistStat; index: number; maxSeconds: number }) {
  return (
    <div style={{
      display: 'grid',
      gridTemplateColumns: '24px 1fr 70px 80px',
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
      <div style={{ overflow: 'hidden' }}>
        <div style={{ 
          overflow: 'hidden',
          textOverflow: 'ellipsis',
          whiteSpace: 'nowrap',
          fontWeight: 500,
        }}>
          {artist.artist}
        </div>
        <div style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
          {artist.track_count} tracks
        </div>
      </div>
      <span style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}>
        {formatDuration(artist.total_seconds)}
      </span>
      <AsciiBar value={artist.total_seconds} max={maxSeconds} />
    </div>
  );
}

// Hourly mini chart
function HourlyMiniChart({ data }: { data: number[] }) {
  const maxValue = Math.max(...data, 1);
  
  return (
    <div style={{ display: 'flex', gap: '2px', alignItems: 'flex-end', height: '40px' }}>
      {data.map((seconds, hour) => {
        const height = maxValue > 0 ? Math.max(3, (seconds / maxValue) * 35) : 3;
        return (
          <div
            key={hour}
            style={{
              flex: 1,
              height: `${height}px`,
              background: seconds > 0 ? 'var(--accent)' : 'var(--border)',
              borderRadius: '2px',
            }}
            title={`${hour}:00 - ${formatDuration(seconds)}`}
          />
        );
      })}
    </div>
  );
}

// Media entry row
function MediaEntryRow({ entry }: { entry: MediaHistoryEntry }) {
  return (
    <div style={{
      display: 'grid',
      gridTemplateColumns: '50px 1fr 70px',
      gap: 'var(--space-sm)',
      padding: 'var(--space-sm) 0',
      borderBottom: '1px solid var(--border)',
      fontSize: '12px',
      alignItems: 'center',
    }}>
      <span style={{ color: 'var(--text-muted)', fontVariantNumeric: 'tabular-nums' }}>
        {formatTime(entry.timestamp)}
      </span>
      <div style={{ overflow: 'hidden' }}>
        <div style={{ 
          overflow: 'hidden',
          textOverflow: 'ellipsis',
          whiteSpace: 'nowrap',
          fontWeight: 500,
        }}>
          {entry.media_title}
        </div>
        <div style={{ 
          fontSize: '11px', 
          color: 'var(--text-muted)',
          display: 'flex',
          gap: '6px',
        }}>
          {entry.media_artist && <span>{entry.media_artist}</span>}
          <span style={{ opacity: 0.5 }}>{entry.app_name}</span>
        </div>
      </div>
      <span style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums', color: 'var(--text-secondary)' }}>
        {formatDuration(entry.duration_seconds)}
      </span>
    </div>
  );
}

export function MediaHistory() {
  const [period, setPeriod] = useState<Period>('today');
  
  const { start, end } = useMemo(() => getDateRange(period), [period]);
  const { entries, loading: entriesLoading } = useMediaHistory(start, end);
  const { stats, loading: statsLoading } = useMediaStats(start, end);

  const loading = entriesLoading || statsLoading;
  const maxArtistSeconds = stats?.top_artists[0]?.total_seconds || 0;

  const periodLabels = { today: 'heute', week: '7 tage', month: '30 tage' };

  return (
    <div>
      {/* Header */}
      <div class="page-header">
        <h1 class="page-title">media</h1>
        <div style={{ display: 'flex', gap: '4px' }}>
          {(['today', 'week', 'month'] as Period[]).map(p => (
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
          {/* Stats */}
          <div class="card" style={{ marginBottom: 'var(--space-md)' }}>
            <div style={{
              display: 'grid',
              gridTemplateColumns: 'repeat(3, 1fr)',
              gap: 'var(--space-lg)',
            }}>
              <div>
                <div class="stat-label">horzeit</div>
                <div class="stat-value mono-accent" style={{ fontSize: '20px' }}>
                  {formatDuration(stats?.total_time || 0)}
                </div>
              </div>
              <div>
                <div class="stat-label">tracks</div>
                <div class="stat-value" style={{ fontSize: '20px' }}>
                  {stats?.total_tracks || 0}
                </div>
              </div>
              <div>
                <div class="stat-label">top artist</div>
                <div style={{ fontSize: '14px', fontWeight: 500, marginTop: '4px' }}>
                  {stats?.top_artists[0]?.artist || '-'}
                </div>
              </div>
            </div>
          </div>

          {/* Charts & Artists */}
          <div class="grid grid-2" style={{ marginBottom: 'var(--space-md)' }}>
            {/* Hourly */}
            <div class="card">
              <div class="card-header">
                <span class="card-title">aktivitat</span>
              </div>
              {stats?.hourly_usage && <HourlyMiniChart data={stats.hourly_usage} />}
              <div style={{ 
                display: 'flex', 
                justifyContent: 'space-between',
                marginTop: '4px',
                fontSize: '9px',
                color: 'var(--text-muted)',
              }}>
                <span>00:00</span>
                <span>12:00</span>
                <span>23:00</span>
              </div>
            </div>

            {/* Top Artists */}
            <div class="card">
              <div class="card-header">
                <span class="card-title">top artists</span>
              </div>
              {stats?.top_artists.slice(0, 5).map((artist, i) => (
                <ArtistRow key={artist.artist} artist={artist} index={i} maxSeconds={maxArtistSeconds} />
              ))}
              {!stats?.top_artists.length && <div class="empty-state">keine daten</div>}
            </div>
          </div>

          {/* Sources */}
          {stats?.top_apps && stats.top_apps.length > 0 && (
            <div class="card" style={{ marginBottom: 'var(--space-md)' }}>
              <div class="card-header">
                <span class="card-title">quellen</span>
              </div>
              <div style={{ display: 'flex', gap: 'var(--space-md)', flexWrap: 'wrap' }}>
                {stats.top_apps.map(app => (
                  <div key={app.app_name} style={{
                    fontSize: '12px',
                    display: 'flex',
                    alignItems: 'center',
                    gap: 'var(--space-sm)',
                  }}>
                    <span style={{ color: 'var(--accent)' }}>{'>'}</span>
                    <span>{app.app_name}</span>
                    <span style={{ color: 'var(--text-muted)' }}>
                      {formatDuration(app.total_seconds)}
                    </span>
                    <span style={{ fontSize: '10px', color: 'var(--text-dim)' }}>
                      ({Math.round(app.percentage)}%)
                    </span>
                  </div>
                ))}
              </div>
            </div>
          )}

          {/* History */}
          <div class="card">
            <div class="card-header">
              <span class="card-title">verlauf</span>
              <span style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
                {entries.length} eintrage
              </span>
            </div>
            <div style={{ maxHeight: '400px', overflowY: 'auto' }}>
              {entries.slice(0, 50).map(entry => (
                <MediaEntryRow key={entry.id} entry={entry} />
              ))}
              {entries.length === 0 && (
                <div class="empty-state">
                  keine media-daten
                </div>
              )}
              {entries.length > 50 && (
                <div style={{ 
                  padding: 'var(--space-sm)', 
                  textAlign: 'center',
                  fontSize: '11px',
                  color: 'var(--text-muted)',
                }}>
                  +{entries.length - 50} weitere
                </div>
              )}
            </div>
          </div>
        </>
      )}
    </div>
  );
}
