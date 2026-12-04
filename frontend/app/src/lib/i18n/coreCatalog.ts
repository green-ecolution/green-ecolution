import type de from '@/locales/de'

declare module '@/lib/i18n/catalogs' {
  interface Catalogs {
    core: typeof de
  }
}
