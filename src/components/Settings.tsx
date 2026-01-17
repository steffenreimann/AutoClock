import { useState, useEffect } from 'preact/hooks';
import { invoke } from '@tauri-apps/api/core';

// Toggle Switch Component
function Toggle({ checked, onChange, disabled }: {
  checked: boolean;
  onChange: () => void;
  disabled?: boolean;
}) {
  return (
    <button
      onClick={onChange}
      disabled={disabled}
      style={{
        width: '36px',
        height: '20px',
        borderRadius: '10px',
        border: 'none',
        background: checked ? 'var(--accent)' : 'var(--bg-tertiary)',
        cursor: disabled ? 'wait' : 'pointer',
        position: 'relative',
        transition: 'background 0.2s',
      }}
    >
      <span style={{
        position: 'absolute',
        top: '2px',
        left: checked ? '18px' : '2px',
        width: '16px',
        height: '16px',
        borderRadius: '50%',
        background: 'var(--text-primary)',
        transition: 'left 0.2s',
      }} />
    </button>
  );
}

// Setting Row Component
function SettingRow({ label, description, children }: {
  label: string;
  description?: string;
  children: any;
}) {
  return (
    <div style={{
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'space-between',
      padding: 'var(--space-sm) 0',
      borderBottom: '1px solid var(--border)',
    }}>
      <div>
        <div style={{ fontSize: '13px', fontWeight: 500 }}>{label}</div>
        {description && (
          <div style={{ fontSize: '11px', color: 'var(--text-muted)', marginTop: '2px' }}>
            {description}
          </div>
        )}
      </div>
      {children}
    </div>
  );
}

// Info Row Component
function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div style={{
      display: 'flex',
      justifyContent: 'space-between',
      padding: 'var(--space-xs) 0',
      fontSize: '12px',
    }}>
      <span style={{ color: 'var(--text-secondary)' }}>{label}</span>
      <span style={{ color: 'var(--text-muted)', fontFamily: 'var(--font-mono)' }}>{value}</span>
    </div>
  );
}

export function Settings() {
  const [autostart, setAutostart] = useState(false);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    checkAutostart();
  }, []);

  const checkAutostart = async () => {
    try {
      const enabled = await invoke<boolean>('is_autostart_enabled');
      setAutostart(enabled);
    } catch (e) {
      console.error('Failed to check autostart:', e);
    } finally {
      setLoading(false);
    }
  };

  const toggleAutostart = async () => {
    try {
      if (autostart) {
        await invoke('disable_autostart');
        setAutostart(false);
      } else {
        await invoke('enable_autostart');
        setAutostart(true);
      }
    } catch (e) {
      console.error('Failed to toggle autostart:', e);
    }
  };

  return (
    <div>
      {/* Header */}
      <div class="page-header">
        <h1 class="page-title">einstellungen</h1>
      </div>

      {/* General Settings */}
      <div class="card" style={{ marginBottom: 'var(--space-md)' }}>
        <div class="card-header">
          <span class="card-title">allgemein</span>
        </div>
        
        <SettingRow 
          label="autostart" 
          description="app beim systemstart automatisch starten"
        >
          <Toggle 
            checked={autostart} 
            onChange={toggleAutostart}
            disabled={loading}
          />
        </SettingRow>
      </div>

      {/* About */}
      <div class="card" style={{ marginBottom: 'var(--space-md)' }}>
        <div class="card-header">
          <span class="card-title">info</span>
        </div>
        
        <InfoRow label="version" value="0.1.0" />
        <InfoRow label="framework" value="tauri + preact" />
        <InfoRow label="design" value="opencode-style" />
      </div>

      {/* Privacy */}
      <div class="card">
        <div class="card-header">
          <span class="card-title">datenschutz</span>
        </div>
        
        <div style={{ 
          fontSize: '12px', 
          color: 'var(--text-secondary)', 
          lineHeight: 1.6,
        }}>
          <p style={{ marginBottom: 'var(--space-sm)' }}>
            <span style={{ color: 'var(--accent)' }}>{'>'}</span> alle daten werden{' '}
            <strong style={{ color: 'var(--text-primary)' }}>lokal</strong> gespeichert
          </p>
          <p style={{ marginBottom: 'var(--space-sm)' }}>
            <span style={{ color: 'var(--accent)' }}>{'>'}</span> keine daten werden an externe server gesendet
          </p>
          <p>
            <span style={{ color: 'var(--accent)' }}>{'>'}</span> datenbank kann jederzeit geloscht werden
          </p>
        </div>
      </div>

      {/* Keyboard Shortcuts */}
      <div class="card" style={{ marginTop: 'var(--space-md)' }}>
        <div class="card-header">
          <span class="card-title">tastaturkurzel</span>
        </div>
        
        <div style={{ fontSize: '12px' }}>
          <div style={{ 
            display: 'grid', 
            gridTemplateColumns: '60px 1fr', 
            gap: 'var(--space-sm)',
            padding: 'var(--space-xs) 0',
          }}>
            <span class="kbd">d</span>
            <span style={{ color: 'var(--text-secondary)' }}>dashboard</span>
          </div>
          <div style={{ 
            display: 'grid', 
            gridTemplateColumns: '60px 1fr', 
            gap: 'var(--space-sm)',
            padding: 'var(--space-xs) 0',
          }}>
            <span class="kbd">t</span>
            <span style={{ color: 'var(--text-secondary)' }}>timeline</span>
          </div>
          <div style={{ 
            display: 'grid', 
            gridTemplateColumns: '60px 1fr', 
            gap: 'var(--space-sm)',
            padding: 'var(--space-xs) 0',
          }}>
            <span class="kbd">s</span>
            <span style={{ color: 'var(--text-secondary)' }}>statistiken</span>
          </div>
          <div style={{ 
            display: 'grid', 
            gridTemplateColumns: '60px 1fr', 
            gap: 'var(--space-sm)',
            padding: 'var(--space-xs) 0',
          }}>
            <span class="kbd">,</span>
            <span style={{ color: 'var(--text-secondary)' }}>einstellungen</span>
          </div>
        </div>
      </div>
    </div>
  );
}
