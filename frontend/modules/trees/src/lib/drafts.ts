import {
  draftResolver,
  treesValidateTreeDraft,
  type IssueTranslator,
} from '@green-ecolution/domain-wasm'
import type { FieldValues, Resolver } from 'react-hook-form'

export const treeDraftResolver = <TForm extends FieldValues>(
  translate: IssueTranslator,
): Resolver<TForm> => draftResolver<TForm>(treesValidateTreeDraft, translate)
