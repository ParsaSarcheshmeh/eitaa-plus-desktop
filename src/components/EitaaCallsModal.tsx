import { invoke } from '@tauri-apps/api/core';
import {
  CheckCircle2,
  ExternalLink,
  Mic,
  MicOff,
  Phone,
  PhoneCall,
  Radio,
  RefreshCw,
  ShieldAlert,
  Users,
  X,
} from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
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
  const [liveUrl, setLiveUrl] = useState('');

  const streamRef = useRef<MediaStream | null>(null);
  const ctxRef = useRef<AudioContext | null>(null);
  const rafRef = useRef<number>(0);

  const webRtcReady = typeof RTCPeerConnection !== 'undefined';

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
      cancelAnimationFrame(rafRef.current);
      streamRef.current?.getTracks().forEach((t) => t.stop());
      void ctxRef.current?.close().catch(() => {});
    };
  }, []);

  const stopMicTest = () => {
    cancelAnimationFrame(rafRef.current);
    streamRef.current?.getTracks().forEach((t) => t.stop());
    streamRef.current = null;
    void ctxRef.current?.close().catch(() => {});
    ctxRef.current = null;
    setMicTesting(false);
    setMicLevel(0);
  };

  const toggleMicTest = async () => {
    if (micTesting) {
      stopMicTest();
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
      const data = new Uint8Array(analyser.frequencyBinCount);
      setMicTesting(true);
      const tick = () => {
        analyser.getByteTimeDomainData(data);
        let peak = 0;
        for (let i = 0; i < data.length; i++) {
          const v = Math.abs(data[i] - 128);
          if (v > peak) peak = v;
        }
        setMicLevel(Math.min(100, Math.round((peak / 64) * 100)));
        rafRef.current = requestAnimationFrame(tick);
      };
      rafRef.current = requestAnimationFrame(tick);
    } catch (e) {
      onToast(`میکروفون در دسترس نیست: ${String(e)}`);
    }
  };

  const handleRequestCall = async (chatId: string, title: string) => {
    try {
      const msg = await invoke<string>('start_eitaa_group_call', { chatId, title });
      onToast(msg);
      await loadLogs();
    } catch (e) {
      onToast(String(e));
    }
  };

  const handleOpenEitaaWeb = async (customUrl?: string) => {
    try {
      const target = (customUrl || liveUrl).trim() || 'https://web.eitaa.com';
      await invoke('open_eitaa_web_window', { url: target });
      onToast('پنجره بومی ایتا وب با WebRTC فعال باز شد');
    } catch (e) {
      onToast(String(e));
    }
  };

  const groupChats = dialogs.filter((d) => d.category === 'group' || d.category === 'channel');

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="call-hub-modal" onClick={(e) => e.stopPropagation()}>
        <div className="call-hub-head">
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <div className="call-hub-icon">
              <Radio size={18} />
            </div>
            <div>
              <div style={{ fontWeight: 800, fontSize: '0.98rem' }}>تماس‌ها و پخش زنده ایتا</div>
              <div style={{ fontSize: '0.73rem', color: 'var(--text-secondary)' }}>
                مدیریت تماس‌های صوتی، لایو کانال‌ها و تست سخت‌افزار WebRTC
              </div>
            </div>
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
            <span className={`call-webrtc-badge ${webRtcReady ? 'ok' : 'warn'}`}>
              {webRtcReady ? <CheckCircle2 size={13} /> : <ShieldAlert size={13} />}
              {webRtcReady ? 'WebRTC آماده' : 'WebRTC محدود'}
            </span>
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
                <div style={{ fontWeight: 800, fontSize: '0.9rem' }}>ایتا وب و پخش زنده بومی</div>
                <div style={{ fontSize: '0.75rem', color: 'var(--text-secondary)', marginTop: 2 }}>
                  باز کردن لایو یا جلسه ایتا در پنجره مجزای دسکتاپ با پشتیبانی کامل WebRTC و میکروفون
                </div>
              </div>
              <div style={{ display: 'flex', gap: 8 }}>
                <button
                  className={`call-mini-btn ${micTesting ? 'primary' : ''}`}
                  onClick={() => void toggleMicTest()}
                >
                  {micTesting ? <MicOff size={14} /> : <Mic size={14} />}
                  <span>{micTesting ? 'توقف تست صدا' : 'تست میکروفون'}</span>
                </button>
                <button className="wp-seed-btn" onClick={() => void handleOpenEitaaWeb()}>
                  <ExternalLink size={15} />
                  <span>پنجره پخش زنده</span>
                </button>
              </div>
            </div>

            {micTesting && (
              <div className="call-mic-meter">
                <div className="call-mic-fill" style={{ width: `${micLevel}%` }} />
              </div>
            )}

            <form
              onSubmit={(e) => {
                e.preventDefault();
                void handleOpenEitaaWeb(liveUrl);
              }}
              style={{ display: 'flex', gap: 8 }}
            >
              <input
                className="modal-input"
                dir="ltr"
                value={liveUrl}
                onChange={(e) => setLiveUrl(e.target.value)}
                placeholder="https://web.eitaa.com/... (لینک لایو یا تماس ایتا)"
                style={{ flex: 1 }}
              />
              <button className="call-mini-btn primary" type="submit">
                <ExternalLink size={14} /> ورود
              </button>
            </form>
          </div>

          {activeChat && (
            <div className="call-section">
              <div className="call-section-title">گفتگوی فعلی ({activeChat.title})</div>
              <button
                className="choice-chip active"
                style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 8, padding: '10px 12px' }}
                onClick={() => void handleRequestCall(activeChat.id, activeChat.title)}
              >
                <PhoneCall size={15} />
                <span>ارسال اعلان شروع تماس / بررسی جلسه زنده در این گفتگو</span>
              </button>
            </div>
          )}

          {groupChats.length > 0 && (
            <div className="call-section">
              <div className="call-section-title">گروه‌ها و کانال‌ها</div>
              <div className="call-list">
                {groupChats.slice(0, 5).map((g) => (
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
                      onClick={() => void handleRequestCall(g.id, g.title)}
                    >
                      <Radio size={13} />
                      <span>شروع جلسه</span>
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
                {loading ? 'در حال بررسی گفتگوها...' : 'تماس یا پخش زنده‌ای در پیام‌های بارگذاری‌شده یافت نشد'}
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
                      <span>گفتگو</span>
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
