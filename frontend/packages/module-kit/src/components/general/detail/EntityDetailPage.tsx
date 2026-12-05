import type { ComponentProps, ReactNode } from 'react'
import type { TargetRefDto } from '@green-ecolution/backend-client'
import CommentsSection from '../../comments/CommentsSection'
import EntityDetailHeader from '../EntityDetailHeader'
import EntityDetailActions from './EntityDetailActions'

interface EntityDetailPageProps {
  header: Omit<ComponentProps<typeof EntityDetailHeader>, 'actions'>
  actions?: ComponentProps<typeof EntityDetailActions>
  comments?: TargetRefDto
  children: ReactNode
}

const EntityDetailPage = ({ header, actions, comments, children }: EntityDetailPageProps) => (
  <>
    <EntityDetailHeader {...header} actions={actions && <EntityDetailActions {...actions} />} />
    {children}
    {comments && (
      <div className="mt-6">
        <CommentsSection subject={{ kind: 'target', target: comments }} />
      </div>
    )}
  </>
)

export default EntityDetailPage
