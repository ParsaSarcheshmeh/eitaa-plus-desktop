import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { ArrowLeft, Radio, ShieldCheck, Sparkles } from 'lucide-react';
import appIcon from '../assets/app-icon.png';
import type { AuthStepResponse, ChatDialog } from '../types';

interface Props {
  onAuthenticated: (displayName: string, mode: string, dialogs?: ChatDialog[]) => Promise<void> | void;
}

export function LoginView({ onAuthenticated }: Props) {
  const [tab, setTab] = useState<'phone' | 'eitaayar'>('phone');
  const [step, setStep] = useState<'phone' | 'otp'>('phone');
  const [phone, setPhone] = useState('');
  const [code, setCode] = useState('');
  const [codeHash, setCodeHash] = useState('');
  const [eitaayarToken, setEitaayarToken] = useState('');
  const [channelId, setChannelId] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');
  const [info, setInfo] = useState('');

  const handleSendCode = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);
    try {
      const res = await invoke<AuthStepResponse>('send_phone_code', { phone });
      setCodeHash(res.phone_code_hash ?? '');
      setInfo(res.message);
      setStep('otp');
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleSignIn = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);
    try {
      const res = await invoke<AuthStepResponse>('sign_in_code', {
        phone,
        phoneCodeHash: codeHash,
        code,
      });
      await onAuthenticated(res.display_name || 'کاربر ایتا', 'user');
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleEitaayar = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);
    try {
      const res = await invoke<AuthStepResponse>('connect_eitaayar', {
        token: eitaayarToken,
        channelId,
      });
      await onAuthenticated(res.display_name || 'کانال ایتایار', 'eitaayar');
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handlePreview = async () => {
    setLoading(true);
    try {
      const list = await invoke<ChatDialog[]>('enter_preview_mode');
      await onAuthenticated('پیش‌نمایش امن ایتا', 'preview', list);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="auth-stage">
      <div className="auth-card">
        <div className="auth-brand">
          <img src={appIcon} alt="Eitaa" className="eitaa-logo-badge" style={{ background: 'transparent' }} />
          <div>
            <div style={{ fontSize: '1.26rem', fontWeight: 800 }}>ایتا دسکتاپ (نسخه حریم خصوصی)</div>
            <div style={{ fontSize: '0.82rem', color: 'var(--text-secondary)', marginTop: 3 }}>
              کلاینت غیررسمی Rust + TL Binary بدون تله‌متری
            </div>
          </div>
        </div>

        <div className="privacy-pill-banner">
          <ShieldCheck size={17} />
          <span>مسدودسازی خودکار etrack.eitaa.com، Plausible، statAd و crashReport</span>
        </div>

        <div className="auth-tabs">
          <button
            className={`auth-tab ${tab === 'phone' ? 'active' : ''}`}
            onClick={() => {
              setTab('phone');
              setError('');
            }}
          >
            ورود با شماره موبایل
          </button>
          <button
            className={`auth-tab ${tab === 'eitaayar' ? 'active' : ''}`}
            onClick={() => {
              setTab('eitaayar');
              setError('');
            }}
          >
            اتصال کانال ایتایار
          </button>
        </div>

        {error && <div className="auth-error">{error}</div>}
        {info && !error && <div className="privacy-pill-banner">{info}</div>}

        {tab === 'phone' && step === 'phone' && (
          <form onSubmit={handleSendCode}>
            <label className="field-label">شماره موبایل ایران</label>
            <input
              className="eitaa-input"
              dir="ltr"
              placeholder="09123456789"
              value={phone}
              onChange={(e) => setPhone(e.target.value)}
              required
            />
            <button className="btn-primary" type="submit" disabled={loading}>
              <span>{loading ? 'در حال ارسال بسته TL به سرور ایتا...' : 'دریافت کد تایید ایتا'}</span>
              <ArrowLeft size={17} />
            </button>
          </form>
        )}

        {tab === 'phone' && step === 'otp' && (
          <form onSubmit={handleSignIn}>
            <label className="field-label">کد تایید ارسال‌شده به {phone}</label>
            <input
              className="eitaa-input"
              dir="ltr"
              placeholder="کد تایید"
              value={code}
              onChange={(e) => setCode(e.target.value)}
              required
            />
            <button className="btn-primary" type="submit" disabled={loading}>
              <span>{loading ? 'در حال تایید...' : 'تایید و ورود'}</span>
              <ArrowLeft size={17} />
            </button>
            <button type="button" className="btn-ghost" onClick={() => setStep('phone')}>
              تغییر شماره موبایل
            </button>
          </form>
        )}

        {tab === 'eitaayar' && (
          <form onSubmit={handleEitaayar}>
            <label className="field-label">توکن ایتایار (eitaayar.ir)</label>
            <input
              className="eitaa-input"
              dir="ltr"
              placeholder="bot_token"
              value={eitaayarToken}
              onChange={(e) => setEitaayarToken(e.target.value)}
              required
            />
            <label className="field-label">شناسه کانال</label>
            <input
              className="eitaa-input"
              dir="ltr"
              placeholder="@channel_username"
              value={channelId}
              onChange={(e) => setChannelId(e.target.value)}
              required
            />
            <button className="btn-primary" type="submit" disabled={loading}>
              <Radio size={17} />
              <span>{loading ? 'در حال اتصال...' : 'اتصال کانال ایتایار'}</span>
            </button>
          </form>
        )}

        <button className="btn-ghost" onClick={handlePreview} disabled={loading}>
          <Sparkles size={15} style={{ verticalAlign: 'middle', marginLeft: 6 }} />
          باز کردن فضای پیش‌نمایش و بررسی طراحی
        </button>
      </div>
    </div>
  );
}
