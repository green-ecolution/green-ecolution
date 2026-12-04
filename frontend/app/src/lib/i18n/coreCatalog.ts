import type de from '@/locales/de'

declare module '@green-ecolution/module-kit/lib/i18n/catalogs' {
  interface Catalogs {
    core: typeof de
  }
}
