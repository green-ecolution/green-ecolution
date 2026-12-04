import { useQuery } from '@tanstack/react-query'
import { modulesQuery } from '@green-ecolution/module-kit/api/queries'
import { useAuthSession } from '@green-ecolution/module-kit/lib/auth/authSessionContext'
import { activeModuleKeys } from '@green-ecolution/module-kit/modules/activeModules'
import { handbookIndex } from './index'
import { chapterFilter, type ChapterFilter } from './visibility'

/** /help is public, so this never suspends and asks for modules only when logged in. */
export function useChapterVisibility(): ChapterFilter {
  const { isAuthenticated } = useAuthSession()
  const { data } = useQuery({ ...modulesQuery(), enabled: isAuthenticated })

  return chapterFilter(handbookIndex.chapters, {
    loggedIn: isAuthenticated,
    activeKeys: data ? activeModuleKeys(data) : undefined,
  })
}
