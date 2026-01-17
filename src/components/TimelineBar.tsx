import { useState, useMemo, useRef, useCallback, useEffect } from 'preact/hooks';
import type { TimelineEntry } from '../types';
import { getCategoryColor, formatTime, formatDuration } from '../types';

interface TimelineBarProps {
  entries: TimelineEntry[];
}

interface BarSegment {
  entry: TimelineEntry;
  startMinutes: number;
  durationMinutes: number;
}

const MIN_HOURS = 0.5;
const MAX_HOURS = 24;
const ZOOM_FACTOR = 1.3;

export function TimelineBar({ entries }: TimelineBarProps) {
  const [hoveredSegment, setHoveredSegment] = useState<BarSegment | null>(null);
  const [tooltipPos, setTooltipPos] = useState({ x: 0, y: 0 });
  const [visibleHours, setVisibleHours] = useState(MAX_HOURS);
  const [viewStart, setViewStart] = useState(0);
  const [isDragging, setIsDragging] = useState(false);
  const [dragStartX, setDragStartX] = useState(0);
  const [dragStartView, setDragStartView] = useState(0);
  const barRef = useRef<HTMLDivElement>(null);

  const isZoomed = visibleHours < MAX_HOURS;

  if (entries.length === 0) return null;

  const visibleMinutes = visibleHours * 60;

  const segments: BarSegment[] = useMemo(() => {
    return entries.map(entry => {
      const date = new Date(entry.timestamp);
      const startMinutes = date.getHours() * 60 + date.getMinutes();
      const durationMinutes = Math.max(entry.duration_seconds / 60, 1);
      return { entry, startMinutes, durationMinutes };
    });
  }, [entries]);

  const visibleSegments = useMemo(() => {
    const viewStartMinutes = viewStart * 60;
    const viewEndMinutes = viewStartMinutes + visibleMinutes;
    
    return segments.filter(s => {
      const segEnd = s.startMinutes + s.durationMinutes;
      return s.startMinutes < viewEndMinutes && segEnd > viewStartMinutes;
    });
  }, [segments, viewStart, visibleMinutes]);

  const handleMouseMove = (e: MouseEvent, segment: BarSegment) => {
    setTooltipPos({ x: e.clientX, y: e.clientY });
    setHoveredSegment(segment);
  };

  const handleWheel = useCallback((e: WheelEvent) => {
    e.preventDefault();
    
    const bar = barRef.current;
    if (!bar) return;
    
    const rect = bar.getBoundingClientRect();
    const mouseX = e.clientX - rect.left;
    const mousePercent = mouseX / rect.width;
    const mouseHour = viewStart + mousePercent * visibleHours;
    
    const zoomIn = e.deltaY < 0;
    let newVisibleHours = zoomIn 
      ? visibleHours / ZOOM_FACTOR 
      : visibleHours * ZOOM_FACTOR;
    
    newVisibleHours = Math.max(MIN_HOURS, Math.min(MAX_HOURS, newVisibleHours));
    
    let newViewStart = mouseHour - mousePercent * newVisibleHours;
    newViewStart = Math.max(0, Math.min(24 - newVisibleHours, newViewStart));
    
    setVisibleHours(newVisibleHours);
    setViewStart(newViewStart);
  }, [viewStart, visibleHours]);

  const handleMouseDown = useCallback((e: MouseEvent) => {
    if (!isZoomed) return;
    e.preventDefault();
    setIsDragging(true);
    setDragStartX(e.clientX);
    setDragStartView(viewStart);
  }, [isZoomed, viewStart]);

  const handleDragMove = useCallback((e: MouseEvent) => {
    if (!isDragging) return;
    
    const bar = barRef.current;
    if (!bar) return;
    
    const rect = bar.getBoundingClientRect();
    const deltaX = e.clientX - dragStartX;
    const deltaHours = -(deltaX / rect.width) * visibleHours;
    
    let newViewStart = dragStartView + deltaHours;
    newViewStart = Math.max(0, Math.min(24 - visibleHours, newViewStart));
    
    setViewStart(newViewStart);
  }, [isDragging, dragStartX, dragStartView, visibleHours]);

  const handleDragEnd = useCallback(() => {
    setIsDragging(false);
  }, []);

  useEffect(() => {
    if (isDragging) {
      window.addEventListener('mousemove', handleDragMove);
      window.addEventListener('mouseup', handleDragEnd);
      return () => {
        window.removeEventListener('mousemove', handleDragMove);
        window.removeEventListener('mouseup', handleDragEnd);
      };
    }
  }, [isDragging, handleDragMove, handleDragEnd]);

  const handleDoubleClick = useCallback(() => {
    setVisibleHours(MAX_HOURS);
    setViewStart(0);
  }, []);

  const hourMarkers = useMemo(() => {
    const markers = [];
    let step: number;
    if (visibleHours <= 1) step = 0.25;
    else if (visibleHours <= 3) step = 0.5;
    else if (visibleHours <= 6) step = 1;
    else if (visibleHours <= 12) step = 2;
    else step = 6;
    
    for (let h = Math.ceil(viewStart / step) * step; h <= viewStart + visibleHours; h += step) {
      const percent = ((h - viewStart) / visibleHours) * 100;
      if (percent >= 0 && percent <= 100) {
        const hours = Math.floor(h);
        const minutes = Math.round((h - hours) * 60);
        markers.push({
          hour: h,
          label: `${hours.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}`,
          percent
        });
      }
    }
    return markers;
  }, [viewStart, visibleHours]);

  const getSegmentStyle = (segment: BarSegment) => {
    const viewStartMinutes = viewStart * 60;
    const relativeStart = segment.startMinutes - viewStartMinutes;
    const startPercent = Math.max(0, (relativeStart / visibleMinutes) * 100);
    const endPercent = Math.min(100, ((relativeStart + segment.durationMinutes) / visibleMinutes) * 100);
    const widthPercent = Math.max(endPercent - startPercent, 0.5);
    
    return {
      left: `${startPercent}%`,
      width: `${widthPercent}%`,
      backgroundColor: getCategoryColor(segment.entry.category),
    };
  };

  const formatViewRange = () => {
    const startH = Math.floor(viewStart);
    const startM = Math.round((viewStart - startH) * 60);
    const endHour = viewStart + visibleHours;
    const endH = Math.floor(endHour);
    const endM = Math.round((endHour - endH) * 60);
    return `${startH.toString().padStart(2, '0')}:${startM.toString().padStart(2, '0')} - ${endH.toString().padStart(2, '0')}:${endM.toString().padStart(2, '0')}`;
  };

  return (
    <div class="timeline-bar-container">
      {/* Zoom info */}
      <div style={{ 
        display: 'flex', 
        justifyContent: 'space-between', 
        alignItems: 'center',
        marginBottom: '6px',
        fontSize: '10px',
        color: 'var(--text-muted)',
      }}>
        <span style={{ fontVariantNumeric: 'tabular-nums' }}>
          {isZoomed ? formatViewRange() : 'ganzer tag'}
          {isZoomed && ` (${visibleHours >= 1 ? `${visibleHours.toFixed(1)}h` : `${Math.round(visibleHours * 60)}min`})`}
        </span>
        <span>
          {isZoomed ? 'drag | doppelklick = reset' : 'scroll = zoom'}
        </span>
      </div>

      {/* Mini overview when zoomed */}
      {isZoomed && (
        <div style={{ 
          height: '8px', 
          background: 'var(--bg-tertiary)', 
          borderRadius: 'var(--radius-sm)',
          marginBottom: '6px',
          position: 'relative',
          overflow: 'hidden',
        }}>
          {segments.map((segment, i) => (
            <div
              key={i}
              style={{
                position: 'absolute',
                left: `${(segment.startMinutes / 1440) * 100}%`,
                width: `${Math.max((segment.durationMinutes / 1440) * 100, 0.3)}%`,
                height: '100%',
                backgroundColor: getCategoryColor(segment.entry.category),
                opacity: 0.5,
              }}
            />
          ))}
          <div style={{
            position: 'absolute',
            left: `${(viewStart / 24) * 100}%`,
            width: `${(visibleHours / 24) * 100}%`,
            height: '100%',
            border: '1px solid var(--accent)',
            borderRadius: 'var(--radius-sm)',
            background: 'rgba(34, 197, 94, 0.1)',
            boxSizing: 'border-box',
          }} />
        </div>
      )}

      {/* Hour labels */}
      <div style={{
        display: 'flex',
        justifyContent: 'space-between',
        marginBottom: '4px',
        fontSize: '9px',
        color: 'var(--text-muted)',
        fontVariantNumeric: 'tabular-nums',
      }}>
        {hourMarkers.slice(0, 7).map(m => (
          <span key={m.hour}>{m.label}</span>
        ))}
      </div>

      {/* Main bar */}
      <div 
        ref={barRef}
        class="timeline-bar"
        onWheel={handleWheel}
        onMouseDown={handleMouseDown}
        onDblClick={handleDoubleClick}
        style={{ 
          cursor: isDragging ? 'grabbing' : isZoomed ? 'grab' : 'default',
          userSelect: 'none',
        }}
      >
        {visibleSegments.map((segment, i) => (
          <div
            key={i}
            class="timeline-bar-segment"
            style={getSegmentStyle(segment)}
            onMouseMove={(e) => handleMouseMove(e as MouseEvent, segment)}
            onMouseLeave={() => setHoveredSegment(null)}
          />
        ))}
      </div>

      {/* Tooltip */}
      {hoveredSegment && (
        <div
          class="tooltip"
          style={{
            left: `${tooltipPos.x}px`,
            top: `${tooltipPos.y - 60}px`,
            transform: 'translateX(-50%)',
          }}
        >
          <div style={{ fontWeight: 600, marginBottom: '2px' }}>
            {hoveredSegment.entry.app_name}
          </div>
          <div style={{ fontSize: '10px', color: 'var(--text-muted)' }}>
            {formatTime(hoveredSegment.entry.timestamp)} | {formatDuration(hoveredSegment.entry.duration_seconds)}
          </div>
        </div>
      )}
    </div>
  );
}
