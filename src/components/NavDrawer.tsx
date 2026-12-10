import {
  Bookmark,
  LogOut,
  Megaphone,
  Moon,
  Phone,
  Radio,
  Settings,
  ShieldCheck,
  Sun,
  Users,
  X,
} from 'lucide-react';
import appIcon from '../assets/app-icon.png';
import type { PrivacySnapshot, StoredSession } from '../types';

interface Props {
  open: boolean;
  session: StoredSession;
  privacy: PrivacySnapshot | null;
  theme: 'light' | 'dark';
  onClose: () => void;
  onToggleTheme: () => void;
  onOpenSaved: () => void;
  onSelectFolder: (f: string) => void;
  onOpenCalls: () => void;
  onOpenSettings: () => void;
  onOpenPrivacy: () => void;
  onLogout: () => void;
}

export function NavDrawer({
  open,
  session,
  privacy,
  theme,
  onClose,
  onToggleTheme,
  onOpenSaved,
  onSelectFolder,
  onOpenCalls,
  onOpenSettings,
  onOpenPrivacy,
  onLogout,
}: Props) {
  if (!open) return null;

  const words = (session.display_name || 'ایتا').trim().split(/\s+/).filter(Boolean);
  const initials =
    words.length >= 2
      ? `${words[0][0] ?? ''}${words[1][0] ?? ''}`
      : (words[0]?.[0] ?? 'ا').toUpperCase();

  return (
    <div className="tg-drawer-backdrop" onClick={onClose}>
      <aside className="tg-nav-drawer" onClick={(e) => e.stopPropagation()}>
        <div className="tg-nav-hero">
          <div className="tg-nav-hero-top">
            <div className="tg-nav-avatar">{initials}</div>
            <div style={{ display: 'flex', gap: 6 }}>
              <button className="tg-hero-icon-btn" onClick={onToggleTheme} title="تغییر تم روز/شب">
                {theme === 'light' ? <Moon size={17} /> : <Sun size={17} />}
              </button>
              <button className="tg-hero-icon-btn" onClick={onClose} title="بستن">
                <X size={17} />
              </button>
            </div>
          </div>
          <div className="tg-nav-name">{session.display_name || 'کاربر ایتا'}</div>
          <div className="tg-nav-sub">
            {session.phone ? `+${session.phone.replace(/^\+/, '')}` : session.mode === 'eitaayar' ? 'نشست ایتایار' : 'نشست بومی eitaaObject'}
          </div>
        </div>

        <div className="tg-nav-list">
          <button
            className="tg-nav-item"
            onClick={() => {
              onOpenSaved();
              onClose();
            }}
          >
            <Bookmark size={19} />
            <span>پیام‌های ذخیره‌شده</span>
          </button>

          <button
            className="tg-nav-item"
            onClick={() => {
              onSelectFolder('channel');
              onClose();
            }}
          >
            <Megaphone size={19} />
            <span>کانال‌های ایتا</span>
          </button>

          <button
            className="tg-nav-item"
            onClick={() => {
              onSelectFolder('group');
              onClose();
            }}
          >
            <Users size={19} />
            <span>گروه‌ها</span>
          </button>

          <button
            className="tg-nav-item"
            onClick={() => {
              onClose();
              onOpenCalls();
            }}
          >
            <Phone size={19} />
            <span>تماس‌ها و پخش زنده ایتا</span>
            <Radio size={14} style={{ marginRight: 'auto', opacity: 0.7 }} />
          </button>

          <div className="tg-nav-divider" />

          <button
            className="tg-nav-item"
            onClick={() => {
              onClose();
              onOpenPrivacy();
            }}
          >
            <ShieldCheck size={19} />
            <span>سپر حریم خصوصی</span>
            <span className="tg-nav-badge">{privacy?.blocked_count ?? 0}</span>
          </button>

          <button
            className="tg-nav-item"
            onClick={() => {
              onClose();
              onOpenSettings();
            }}
          >
            <Settings size={19} />
            <span>تنظیمات</span>
          </button>

          <div className="tg-nav-divider" />

          <button
            className="tg-nav-item danger"
            onClick={() => {
              onClose();
              onLogout();
            }}
          >
            <LogOut size={19} />
            <span>خروج امن و پاک‌سازی</span>
          </button>
        </div>

        <div className="tg-nav-foot">
          <img src={appIcon} alt="Eitaa" style={{ width: 20, height: 20, borderRadius: 6 }} />
          <span>ایتا دسکتاپ غیررسمی • ضدتله‌متری</span>
        </div>
      </aside>
    </div>
  );
}
