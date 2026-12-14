import { invoke } from '@tauri-apps/api/core'

export const api = {
  
  vaultExists: () => invoke('vault_exists'),
  register: (username, password) => invoke('register', { username, password }),
  unlock: (username, password) => invoke('unlock', { username, password }),
  lock: () => invoke('lock'),
  isUnlocked: () => invoke('is_unlocked'),
  currentUsername: () => invoke('current_username'),
  changePassword: (newPassword) => invoke('change_password', { newPassword }),

  addEntry: (input) => invoke('add_entry', { input }),
  updateEntry: (id, input) => invoke('update_entry', { id, input }),
  deleteEntry: (id) => invoke('delete_entry', { id }),
  toggleFavorite: (id) => invoke('toggle_favorite', { id }),
  getEntry: (id) => invoke('get_entry', { id }),
  listEntries: ({ sort, dir, category, domainId } = {}) =>
    invoke('list_entries', {
      sort: sort || 'updated_at',
      dir: dir || 'desc',
      category: category || null,
      domainId: domainId || null
    }),
  searchEntries: (query) => invoke('search_entries', { query }),
  vaultStats: () => invoke('vault_stats'),

  addDomain: (input) => invoke('add_domain', { input }),
  updateDomain: (id, input) => invoke('update_domain', { id, input }),
  deleteDomain: (id) => invoke('delete_domain', { id }),
  listDomains: () => invoke('list_domains'),

  generatePassword: (opts) => invoke('generate_password', { opts: opts || null }),
  checkPasswordStrength: (pw) => invoke('check_password_strength', { pw }),

  totpForEntry: (id) => invoke('totp_for_entry', { id }),
  totpPreview: (secret) => invoke('totp_preview', { secret }),
  parseOtpauth: (uri) => invoke('parse_otpauth', { uri }),

  backupNow: () => invoke('backup_now'),
  backupExportTo: (path) => invoke('backup_export_to', { path }),
  backupList: () => invoke('backup_list'),
  backupDelete: (path) => invoke('backup_delete', { path }),
  backupPeek: (path) => invoke('backup_peek', { path }),
  backupImport: (path, sourceUsername, sourcePassword) =>
    invoke('backup_import', { path, sourceUsername, sourcePassword }),
  openBackupsFolder: () => invoke('open_backups_folder'),
  openUrl: (url) => invoke('open_url', { url }),

  settingsGet: () => invoke('settings_get'),
  settingsSave: (settings) => invoke('settings_save', { settings })
}
