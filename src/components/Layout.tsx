import type { ComponentChildren } from 'preact';
import { useTrackingStatus, useCurrentActivity, useActiveMediaSessions } from '../hooks/useTracking';
import type { ActiveMediaSession } from '../types';
import { formatDuration } from '../types';

interface LayoutProps {
  children: ComponentChildren;
  currentPage: string;
  onNavigate: (page: string) => void;
}

// Compact media player for sidebar
function MediaPlayerMini({ session, onControl }: { 
  session: ActiveMediaSession; 
  onControl: (action: 'toggle' | 'next' | 'previous') => void;
}) {
  return (
    <div style={{
      padding: '8px',
      background: 'var(--bg-tertiary)',
      borderRadius: 'var(--radius-md)',
      marginBottom: '4px',
      fontSize: '11px',
    }}>
      <div style={{
        display: 'flex',
        alignItems: 'center',
        gap: '6px',
        marginBottom: '6px',
      }}>
        <span style={{ color: session.is_playing ? 'var(--accent)' : 'var(--text-muted)' }}>
          {session.is_playing ? '>' : '|'}
        </span>
        <span style={{
          overflow: 'hidden',
          textOverflow: 'ellipsis',
          whiteSpace: 'nowrap',
          color: 'var(--text-primary)',
          flex: 1,
        }}>
          {session.title}
        </span>
      </div>
      {session.artist && (
        <div style={{
          color: 'var(--text-muted)',
          overflow: 'hidden',
          textOverflow: 'ellipsis',
          whiteSpace: 'nowrap',
          paddingLeft: '14px',
          marginBottom: '6px',
        }}>
          {session.artist}
        </div>
      )}
      <div style={{
        display: 'flex',
        gap: '4px',
        paddingLeft: '14px',
      }}>
        <button
          onClick={() => onControl('previous')}
          style={{
            background: 'transparent',
            border: '1px solid var(--border)',
            borderRadius: 'var(--radius-sm)',
            color: 'var(--text-muted)',
            cursor: 'pointer',
            padding: '2px 6px',
            fontSize: '10px',
          }}
        >
          {'<<'}
        </button>
        <button
          onClick={() => onControl('toggle')}
          style={{
            background: session.is_playing ? 'var(--accent)' : 'var(--bg-hover)',
            border: '1px solid transparent',
            borderRadius: 'var(--radius-sm)',
            color: session.is_playing ? 'var(--bg-primary)' : 'var(--text-primary)',
            cursor: 'pointer',
            padding: '2px 8px',
            fontSize: '10px',
            fontWeight: 600,
          }}
        >
          {session.is_playing ? '||' : '>'}
        </button>
        <button
          onClick={() => onControl('next')}
          style={{
            background: 'transparent',
            border: '1px solid var(--border)',
            borderRadius: 'var(--radius-sm)',
            color: 'var(--text-muted)',
            cursor: 'pointer',
            padding: '2px 6px',
            fontSize: '10px',
          }}
        >
          {'>>'}
        </button>
      </div>
    </div>
  );
}

// Navigation items with keyboard hints
const NAV_ITEMS = [
  { key: 'd', page: 'dashboard', label: 'dashboard', icon: 'grid' },
  { key: 't', page: 'timeline', label: 'timeline', icon: 'list' },
  { key: 's', page: 'statistics', label: 'stats', icon: 'chart' },
  { key: 'b', page: 'browser', label: 'browser', icon: 'globe' },
  { key: 'm', page: 'media', label: 'media', icon: 'play' },
  { key: ',', page: 'settings', label: 'settings', icon: 'gear' },
];

export function Layout({ children, currentPage, onNavigate }: LayoutProps) {
  const { isTracking, toggleTracking } = useTrackingStatus();
  const { activity } = useCurrentActivity();
  const { sessions, controlMedia } = useActiveMediaSessions();

  return (
    <div class="app-layout">
      <aside class="sidebar">
        {/* Logo */}
        <div class="sidebar-logo">autoclock</div>
        
        {/* Divider */}
        <div style={{ 
          borderBottom: '1px solid var(--border)', 
          margin: '0 0 var(--space-sm) 0' 
        }} />
        
        {/* Navigation */}
        <nav class="sidebar-nav">
          {NAV_ITEMS.map(item => (
            <a
              key={item.page}
              class={`nav-item ${currentPage === item.page ? 'active' : ''}`}
              onClick={() => onNavigate(item.page)}
            >
              <span class="kbd">{item.key}</span>
              {item.label}
            </a>
          ))}
        </nav>

        {/* Active Media Players */}
        {sessions.length > 0 && (
          <div style={{ marginTop: 'var(--space-md)' }}>
            <div style={{
              fontSize: '10px',
              color: 'var(--text-muted)',
              textTransform: 'uppercase',
              letterSpacing: '1px',
              marginBottom: '6px',
              padding: '0 var(--space-sm)',
            }}>
              playing
            </div>
            {sessions.map(session => (
              <MediaPlayerMini
                key={session.id}
                session={session}
                onControl={(action) => controlMedia(session.id, action)}
              />
            ))}
          </div>
        )}

        {/* Spacer */}
        <div style={{ flex: 1 }} />

        {/* Current Activity */}
        {activity && isTracking && (
          <div style={{
            padding: 'var(--space-sm)',
            background: 'var(--bg-tertiary)',
            borderRadius: 'var(--radius-md)',
            marginBottom: 'var(--space-sm)',
            fontSize: '11px',
          }}>
            <div style={{
              display: 'flex',
              alignItems: 'center',
              gap: '6px',
            }}>
              <span style={{ color: 'var(--accent)' }}>{'>'}</span>
              <span style={{
                overflow: 'hidden',
                textOverflow: 'ellipsis',
                whiteSpace: 'nowrap',
                flex: 1,
              }}>
                {activity.app_name}
              </span>
              <span style={{ 
                color: 'var(--accent)',
                fontVariantNumeric: 'tabular-nums',
              }}>
                {formatDuration(activity.duration_seconds)}
              </span>
            </div>
            {activity.domain && (
              <div style={{
                color: 'var(--text-muted)',
                overflow: 'hidden',
                textOverflow: 'ellipsis',
                whiteSpace: 'nowrap',
                paddingLeft: '14px',
                marginTop: '2px',
              }}>
                {activity.domain}
              </div>
            )}
          </div>
        )}

        {/* Tracking Status */}
        <button
          class={`tracking-status ${isTracking ? 'active' : 'paused'}`}
          onClick={toggleTracking}
          style={{ 
            width: '100%', 
            border: '1px solid var(--border)',
            cursor: 'pointer',
            justifyContent: 'flex-start',
          }}
        >
          <span class="tracking-dot" />
          <span>{isTracking ? 'tracking' : 'paused'}</span>
        </button>
      </aside>
      
      <main class="main-content">
        {children}
      </main>
    </div>
  );
}
