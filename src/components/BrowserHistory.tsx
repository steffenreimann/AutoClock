import { useState, useMemo } from 'preact/hooks';
import { invoke } from '@tauri-apps/api/core';
import { useBrowserHistory, useBrowserStats } from '../hooks/useTracking';
import { formatDuration, formatTime } from '../types';
import type { BrowserHistoryEntry, DomainStat, BrowserStat } from '../types';

async function openUrl(urlOrDomain: string) {
  const url = urlOrDomain.startsWith('http') ? urlOrDomain : `https://${urlOrDomain}`;
  try {
    await invoke('open_url', { url });
  } catch {
    window.open(url, '_blank');
  }
}

// ASCII Bar
function AsciiBar({ value, max, width = 10 }: { value: number; max: number; width?: number }) {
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

// Domain row
function DomainRow({ stat, index, maxSeconds }: { stat: DomainStat; index: number; maxSeconds: number }) {
  return (
    <div 
      onClick={() => openUrl(stat.domain)}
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
    >
      <span style={{ 
        color: index < 3 ? 'var(--accent)' : 'var(--text-muted)',
        fontWeight: index < 3 ? 600 : 400,
      }}>
        {(index + 1).toString().padStart(2, ' ')}.
      </span>
      <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
        {stat.domain}
      </span>
      <span style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}>
        {formatDuration(stat.total_seconds)}
      </span>
      <AsciiBar value={stat.total_seconds} max={maxSeconds} />
    </div>
  );
}

// Browser row
function BrowserRow({ stat }: { stat: BrowserStat }) {
  return (
    <div style={{
      display: 'grid',
      gridTemplateColumns: '1fr 80px 60px',
      gap: 'var(--space-sm)',
      padding: 'var(--space-xs) 0',
      fontSize: '12px',
      alignItems: 'center',
    }}>
      <span>{stat.browser}</span>
      <span style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}>
        {formatDuration(stat.total_seconds)}
      </span>
      <span style={{ textAlign: 'right', color: 'var(--text-muted)' }}>
        {Math.round(stat.percentage)}%
      </span>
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

// History entry
function HistoryEntry({ entry }: { entry: BrowserHistoryEntry }) {
  const urlToOpen = entry.url || `https://${entry.domain}`;
  
  return (
    <div 
      onClick={() => openUrl(urlToOpen)}
      style={{
        display: 'grid',
        gridTemplateColumns: '50px 1fr 70px',
        gap: 'var(--space-sm)',
        padding: 'var(--space-sm) 0',
        borderBottom: '1px solid var(--border)',
        fontSize: '12px',
        cursor: 'pointer',
        alignItems: 'center',
      }}
    >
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
          {entry.page_title || entry.domain}
        </div>
        <div style={{ 
          fontSize: '11px', 
          color: 'var(--text-muted)',
          overflow: 'hidden',
          textOverflow: 'ellipsis',
          whiteSpace: 'nowrap',
        }}>
          {entry.domain}
        </div>
      </div>
      <span style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums', color: 'var(--text-secondary)' }}>
        {formatDuration(entry.duration_seconds)}
      </span>
    </div>
  );
}

export function BrowserHistory() {
  const today = new Date().toISOString().split('T')[0];
  const weekAgo = new Date(Date.now() - 7 * 24 * 60 * 60 * 1000).toISOString().split('T')[0];

  const [startDate, setStartDate] = useState(weekAgo);
  const [endDate, setEndDate] = useState(today);
  const [searchQuery, setSearchQuery] = useState('');

  const { entries, loading: historyLoading } = useBrowserHistory(startDate, endDate);
  const { stats, loading: statsLoading } = useBrowserStats(startDate, endDate);

  const filteredEntries = useMemo(() => {
    if (!searchQuery) return entries;
    const q = searchQuery.toLowerCase();
    return entries.filter(e => 
      e.domain.toLowerCase().includes(q) ||
      e.page_title.toLowerCase().includes(q)
    );
  }, [entries, searchQuery]);

  const loading = historyLoading || statsLoading;
  const maxDomainSeconds = stats?.top_domains[0]?.total_seconds || 0;

  return (
    <div>
      {/* Header */}
      <div class="page-header">
        <h1 class="page-title">browser</h1>
        <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-sm)' }}>
          <input
            type="date"
            class="input"
            value={startDate}
            onChange={(e) => setStartDate((e.target as HTMLInputElement).value)}
            style={{ width: '120px', fontSize: '11px' }}
          />
          <span style={{ color: 'var(--text-muted)' }}>-</span>
          <input
            type="date"
            class="input"
            value={endDate}
            onChange={(e) => setEndDate((e.target as HTMLInputElement).value)}
            style={{ width: '120px', fontSize: '11px' }}
          />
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
              gridTemplateColumns: 'repeat(4, 1fr)',
              gap: 'var(--space-lg)',
            }}>
              <div>
                <div class="stat-label">browser-zeit</div>
                <div class="stat-value mono-accent" style={{ fontSize: '20px' }}>
                  {formatDuration(stats?.total_time || 0)}
                </div>
              </div>
              <div>
                <div class="stat-label">seitenaufrufe</div>
                <div class="stat-value" style={{ fontSize: '20px' }}>
                  {stats?.total_visits || 0}
                </div>
              </div>
              <div>
                <div class="stat-label">top domain</div>
                <div style={{ fontSize: '14px', fontWeight: 500, marginTop: '4px' }}>
                  {stats?.top_domains[0]?.domain.split('.')[0] || '-'}
                </div>
              </div>
              <div>
                <div class="stat-label">domains</div>
                <div class="stat-value" style={{ fontSize: '20px' }}>
                  {stats?.top_domains.length || 0}
                </div>
              </div>
            </div>
          </div>

          {/* Main Content */}
          <div class="grid grid-2" style={{ marginBottom: 'var(--space-md)' }}>
            {/* Top Domains */}
            <div class="card">
              <div class="card-header">
                <span class="card-title">top domains</span>
              </div>
              {stats?.top_domains.slice(0, 8).map((domain, i) => (
                <DomainRow key={domain.domain} stat={domain} index={i} maxSeconds={maxDomainSeconds} />
              ))}
              {!stats?.top_domains.length && <div class="empty-state">keine daten</div>}
            </div>

            {/* Browsers & Activity */}
            <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--space-md)' }}>
              <div class="card">
                <div class="card-header">
                  <span class="card-title">browser</span>
                </div>
                {stats?.browsers.map(browser => (
                  <BrowserRow key={browser.browser} stat={browser} />
                ))}
                {!stats?.browsers.length && <div class="empty-state">keine daten</div>}
              </div>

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
            </div>
          </div>

          {/* History */}
          <div class="card">
            <div class="card-header">
              <span class="card-title">verlauf</span>
              <input
                type="text"
                class="input"
                placeholder="suche..."
                value={searchQuery}
                onChange={(e) => setSearchQuery((e.target as HTMLInputElement).value)}
                style={{ width: '200px', fontSize: '11px' }}
              />
            </div>
            <div style={{ maxHeight: '400px', overflowY: 'auto' }}>
              {filteredEntries.slice(0, 50).map(entry => (
                <HistoryEntry key={entry.id} entry={entry} />
              ))}
              {filteredEntries.length === 0 && <div class="empty-state">keine daten</div>}
              {filteredEntries.length > 50 && (
                <div style={{ 
                  padding: 'var(--space-sm)', 
                  textAlign: 'center',
                  fontSize: '11px',
                  color: 'var(--text-muted)',
                }}>
                  +{filteredEntries.length - 50} weitere
                </div>
              )}
            </div>
          </div>
        </>
      )}
    </div>
  );
}
