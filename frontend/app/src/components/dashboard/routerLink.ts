import type { LinkProps } from '@tanstack/react-router'
import type { DashboardLink } from '@green-ecolution/module-kit/modules/types'

/** Manifests name their targets as plain data; the router cannot check them against its tree. */
export const routerLink = (link: DashboardLink): LinkProps => link as LinkProps
