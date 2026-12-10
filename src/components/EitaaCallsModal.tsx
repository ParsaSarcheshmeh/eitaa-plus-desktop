import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  ExternalLink,
  Mic,
  MicOff,
  Phone,
  PhoneCall,
  Radio,
  RefreshCw,
  Users,
  X,
} from 'lucide-react';
import type { ChatDialog, EitaaCallLogSummary } from '../types';

interface Props {
  activeChat: ChatDialog | null;
  dialogs: ChatDialog[];
  onClose: () => void;
  onOpenChat: (chatId: string) => void;
  onToast: (msg: string) => void;
}

export function EitaaCallsModal({
  activeChat,
  dialogs,
  onClose,
  onOpenChat,
  onToast,
}: Props) {
  const [logs, setLogs] = useState<EitaaCallLogSummary[]>([]);
  const [loading, setLoading] = useState(false);
  const [micTesting, setMicTesting] = useState(false);
  const [micLevel, setMicLevel] = useState(0);

  const streamRef = useRef<MediaStream | null>(null);
  const ctxRef = useRef<AudioContext | null>(null);
  const rafRef = useRef<number | null>(null);

  const loadLogs = async () => {
    setLoading(true);
    try {
      const items = await invoke<EitaaCallLogSummary[]>('get_eitaa_call_logs');
      setLogs(items);
    } catch {
      setLogs([]);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void loadLogs();
    return () => {
      if (rafRef.current) cancelAnimationFrame(rafRef.current);
      streamRef.current?.getTracks().forEach((t) => t.stop());
      void ctxRef.current?.close().catch(() => {});
    };
  }, []);

  const toggleMicTest = async () => {
    if (micTesting) {
      if (rafRef.current) cancelAnimationFrame(rafRef.current);
      streamRef.current?.getTracks().forEach((t) => t.stop());
      streamRef.current = null;
      void ctxRef.current?.close().catch(() => {});
      ctxRef.current = null;
      setMicTesting(false);
      setMicLevel(0);
      return;
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true, video: false });
      streamRef.current = stream;
      const ctx = new AudioContext();
      ctxRef.current = ctx;
      const src = ctx.createMediaStreamSource(stream);
      const analyser = ctx.createAnalyser();
      analyser.fftSize = 256;
      src.connect(analyser);
      const buf = new Uint8Array(analyser.frequencyBinCount);
      setMicTesting(true);
      const tick = () => {
        analyser.getByteFrequencyData(buf);
        const avg = buf.reduce((a, b) => a + b, 0) / Math.max(1, buf.length);
        setMicLevel(Math.min(100, Math.round((avg / 90) * 100)));
        rafRef.current = requestAnimationFrame(tick);
      };
      tick();
    } catch {
      onToast('میکروفون یافت نشد یا دسترسی آن مسدود است');
    }
  };

  const handleTryGroupCall = async (chatId: string, title: string) => {
    try {
      const msg = await invoke<string>('start_eitaa_group_call', { chatId, title });
      onToast(msg);
    } catch (err) {
      onToast(String(err));
    }
  };

  const handleOpenEitaaWeb = async () => {
    try {
      await invoke('open_eitaa_web_window', { url: 'https://web.eitaa.com' });
      onToast('پنجره امن ایتا وب / پخش زنده باز شد');
    } catch (err) {
      onToast(String(err));
    }
  };

  const groupOrChannels = dialogs.filter(
    (d) => d.category === 'group' || d.category === 'channel'
  );

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="call-hub-modal" onClick={(e) => e.stopPropagation()}>
        <div className="call-hub-head">
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <div className="call-hub-icon">
              <Radio size={18} />
            </div>
            <div>
              <div style={{ fontWeight: 800, fontSize: '0.98rem' }}>تماس‌ها، گفتگوی صوتی و پخش زنده ایتا</div>
              <div style={{ fontSize: '0.73rem', color: 'var(--text-secondary)' }}>
                مدیریت تماس‌های تاریخچه، پخش زنده کانال‌ها و تست میکروفون
              </div>
            </div>
          </div>
          <div style={{ display: 'flex', gap: 6 }}>
            <button className="icon-btn" onClick={() => void loadLogs()} title="به‌روزرسانی">
              <RefreshCw size={16} className={loading ? 'spin' : ''} />
            </button>
            <button className="icon-btn" onClick={onClose}>
              <X size={18} />
            </button>
          </div>
        </div>

        <div className="call-hub-body">
          <div className="call-meet-hero">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}>
              <div>
                <div style={{ fontWeight: 800, fontSize: '0.9rem' }}>پخش زنده و گفتگوی صوتی ایتا</div>
                <div style={{ fontSize: '0.75rem', color: 'var(--text-secondary)', marginTop: 2 }}>
                  تست سخت‌افزار صدا یا ورود سریع به پخش زنده در پنجره ایتا وب
                </div>
              </div>
              <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                <button className="wp-seed-btn" onClick={() => void toggleMicTest()}>
                  {micTesting ? <MicOff size={15} /> : <Mic size={15} />}
                  <span>{micTesting ? 'توقف تست صدا' : 'تست میکروفون'}</span>
                </button>
                <button className="wp-seed-btn" onClick={() => void handleOpenEitaaWeb()}>
                  <ExternalLink size={15} />
                  <span>پخش زنده ایتا وب</span>
                </button>
              </div>
            </div>

            {micTesting && (
              <div className="call-mic-meter">
                <div className="call-mic-fill" style={{ width: `${micLevel}%` }} />
              </div>
            )}
          </div>

          {activeChat && (
            <div className="call-section">
              <div className="call-section-title">گفتگوی فعلی ({activeChat.title})</div>
              <button
                className="choice-chip active"
                style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 8, padding: '10px 12px' }}
                onClick={() => void handleTryGroupCall(activeChat.id, activeChat.title)}
              >
                <Radio size={15} />
                <span>درخواست گفتگوی صوتی زنده / لایو با «{activeChat.title}»</span>
              </button>
            </div>
          )}

          {groupOrChannels.length > 0 && (
            <div className="call-section">
              <div className="call-section-title">گروه‌ها و کانال‌ها</div>
              <div className="call-list">
                {groupOrChannels.slice(0, 5).map((g) => (
                  <div key={g.id} className="call-row">
                    <div className="call-row-badge">
                      <Users size={15} />
                    </div>
                    <div className="call-row-meta">
                      <div className="call-row-title">{g.title}</div>
                      <div className="call-row-sub">{g.category === 'channel' ? 'کانال' : 'گروه'}</div>
                    </div>
                    <button
                      className="call-mini-btn primary"
                      onClick={() => void handleTryGroupCall(g.id, g.title)}
                    >
                      <Radio size={13} />
                      <span>شروع صدا</span>
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}

          <div className="call-section">
            <div className="call-section-title">تماس‌ها و پخش‌های زنده در پیام‌ها</div>
            {logs.length === 0 ? (
              <div className="call-empty">
                {loading ? 'در حال بررسی پیام‌ها...' : 'تماس یا پخش زنده‌ای در پیام‌های بارگذاری‌شده یافت نشد'}
              </div>
            ) : (
              <div className="call-list">
                {logs.map((item) => (
                  <div key={`${item.chat_id}-${item.id}`} className="call-row">
                    <div className={`call-row-badge ${item.missed ? '' : 'live'}`}>
                      <PhoneCall size={15} />
                    </div>
                    <div className="call-row-meta">
                      <div className="call-row-title">{item.title}</div>
                      <div className="call-row-sub">
                        {item.summary} • {item.time}
                      </div>
                    </div>
                    <button
                      className="call-mini-btn"
                      onClick={() => {
                        onOpenChat(item.chat_id);
                        onClose();
                      }}
                    >
                      <Phone size={13} />
                      <span>مشاهده</span>
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
