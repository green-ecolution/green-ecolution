import {
  draftResolver,
  irrigationValidateTreeClusterDraft,
  type IssueTranslator,
} from '@green-ecolution/domain-wasm'
import type { FieldValues, Resolver } from 'react-hook-form'

export const clusterDraftResolver = <TForm extends FieldValues>(
  translate: IssueTranslator,
): Resolver<TForm> => draftResolver<TForm>(irrigationValidateTreeClusterDraft, translate)
