export interface MediaAttachment {
  kind: 'photo' | 'video' | 'voice' | 'audio' | 'gif' | 'sticker' | 'document' | string;
  file_id: string;
  access_hash: string;
  storage_version?: number | null;
  file_ref_b64?: string;
  thumb_size?: string;
  file_size: number;
  file_name: string;
  mime_type: string;
  thumb_data_url?: string | null;
  duration_secs?: number | null;
}

export interface MediaPayload {
  data_url: string;
  mime_type: string;
  byte_len: number;
}

export interface ReactionItem {
  emoji: string;
  count: number;
  me: boolean;
}

export interface ChatMessage {
  id: string;
  sender: string;
  text: string;
  time: string;
  outgoing: boolean;
  status: string;
  reply_to?: string | null;
  reactions: ReactionItem[];
  views?: string | null;
  is_voice?: boolean;
  voice_duration?: string | null;
  media?: MediaAttachment | null;
}

export interface ChatDialog {
  id: string;
  title: string;
  category: 'private' | 'group' | 'channel' | 'bot' | string;
  avatar_initials: string;
  avatar_color: string;
  avatar_file_id?: string | null;
  avatar_access_hash?: string | null;
  avatar_storage_version?: number | null;
  handle?: string | null;
  is_official?: boolean;
  is_bot?: boolean;
  last_message: string;
  last_time: string;
  unread: number;
  pinned: boolean;
  verified: boolean;
  online: boolean;
  subtitle: string;
  bio: string;
  messages: ChatMessage[];
}

export interface AuthStepResponse {
  status: string;
  phone_code_hash?: string | null;
  display_name?: string | null;
  message: string;
}

export interface BlockedEvent {
  timestamp: string;
  target: string;
  reason: string;
}

export interface PrivacySnapshot {
  blocked_count: number;
  allowed_count: number;
  allowed_hosts: string[];
  blocked_hosts: string[];
  blocked_tl_methods: string[];
  recent_blocks: BlockedEvent[];
  ghost_mode: boolean;
  strip_fingerprints: boolean;
}

export interface AppPreferences {
  accent_color: string;
  bubble_theme: 'brand' | 'classic' | 'slate' | 'sepia' | 'forest' | string;
  wallpaper: string;
  wallpaper_opacity: number;
  wallpaper_seed: number;
  wallpaper_scale: number;
  wallpaper_color: string;
  wallpaper_bg: string;
  font_family: 'vazirmatn' | 'system' | 'rounded' | 'mono' | string;
  font_size: number;
  bubble_radius: number;
  compact_mode: boolean;
  animations_enabled: boolean;
  show_hover_tools: boolean;
  show_titlebar_status: boolean;
  privacy_blur: boolean;
  guard_links: boolean;
  auto_lock_mins: number;
  auto_load_media: boolean;
  send_on_enter: boolean;
  sound_enabled: boolean;
}

export interface StoredSession {
  mode: string;
  phone: string;
  display_name?: string | null;
  imei?: string;
  ghost_mode: boolean;
  strip_fingerprints: boolean;
  has_pin: boolean;
  theme: string;
  prefs: AppPreferences;
}

export interface EitaaCallLogSummary {
  id: string;
  chat_id: string;
  title: string;
  summary: string;
  time: string;
  missed: boolean;
}
