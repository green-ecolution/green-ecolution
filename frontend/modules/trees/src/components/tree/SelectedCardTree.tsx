import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { Trash2 } from 'lucide-react'
import { ListCard, ListCardContent, ListCardActions, Button } from '@green-ecolution/ui'
import { treeQueries } from '../../api/queries'

interface SelectedCardTreeProps {
  id: string
  onClick?: (id: string) => void
}

const SelectedCardTree = ({ onClick, id }: SelectedCardTreeProps) => {
  const { t } = useTranslation(['trees', 'common'])
  // useQuery (not suspense) so adding a card doesn't suspend and flicker the panel.
  const { data } = useQuery(treeQueries.detail(id))

  return (
    <ListCard size="compact" hoverable={false} className="mb-3">
      <ListCardContent>
        <span className="font-medium">
          <strong className="font-semibold">{t('selectedCard.label')}</strong>
          {data ? (
            <>
              &nbsp;{data.species} · {data.number} · {data.plantingYear}
            </>
          ) : (
            <>&nbsp;{t('common:state.loadingInline')}</>
          )}
        </span>
      </ListCardContent>
      {onClick && (
        <ListCardActions>
          <Button
            type="button"
            variant="ghost"
            size="icon"
            className="text-dark-600 hover:text-destructive"
            onClick={() => onClick(id)}
          >
            <Trash2 className="w-5 h-5" />
            <span className="sr-only">{t('selectedCard.removeAriaLabel')}</span>
          </Button>
        </ListCardActions>
      )}
    </ListCard>
  )
}

export default SelectedCardTree
