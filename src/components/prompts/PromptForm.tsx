import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Textarea } from '@/components/ui/textarea'
import { Label } from '@/components/ui/label'
import { TagInput, type Tag } from '@/components/ui/tag-input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { useCreatePrompt, useUpdatePrompt } from '@/services/prompts'
import type { Prompt } from '@/lib/tauri-bindings'

const MODEL_OPTIONS = [
  'Claude',
  'GPT-4',
  'GPT-4o',
  'Gemini',
  'Llama',
  'Mistral',
] as const

interface PromptFormProps {
  prompt?: Prompt
  onDone: () => void
  folderId?: number | null
}

export function PromptForm({ prompt, onDone, folderId }: PromptFormProps) {
  const { t } = useTranslation()
  const createPrompt = useCreatePrompt()
  const updatePrompt = useUpdatePrompt()

  const [title, setTitle] = useState(prompt?.title ?? '')
  const [content, setContent] = useState(prompt?.content ?? '')
  const [modelType, setModelType] = useState(prompt?.model_type ?? '')
  const [isCustomModel, setIsCustomModel] = useState(
    () =>
      !!prompt?.model_type &&
      !MODEL_OPTIONS.includes(
        prompt.model_type as (typeof MODEL_OPTIONS)[number]
      )
  )
  const [tags, setTags] = useState<Tag[]>(
    prompt?.labels.map(l => ({ id: crypto.randomUUID(), text: l })) ?? []
  )

  const isEditing = !!prompt
  const isPending = createPrompt.isPending || updatePrompt.isPending

  const handleModelChange = (value: string) => {
    if (value === '__none__') {
      setModelType('')
      setIsCustomModel(false)
    } else if (value === '__other__') {
      setIsCustomModel(true)
      setModelType('')
    } else {
      setModelType(value)
      setIsCustomModel(false)
    }
  }

  const selectValue = isCustomModel ? '__other__' : modelType || '__none__'

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()

    const labels = tags.map(t => t.text)

    if (isEditing) {
      updatePrompt.mutate(
        {
          id: prompt.id,
          title,
          content,
          model_type: modelType || null,
          labels,
        },
        { onSuccess: onDone }
      )
    } else {
      createPrompt.mutate(
        {
          title,
          content,
          model_type: modelType || null,
          folder_id: folderId ?? null,
          labels,
        },
        { onSuccess: onDone }
      )
    }
  }

  return (
    <form onSubmit={handleSubmit} className="flex flex-col gap-4 p-4">
      <div className="space-y-2">
        <Label htmlFor="title">{t('prompts.form.title')}</Label>
        <Input
          id="title"
          value={title}
          onChange={e => setTitle(e.target.value)}
          placeholder={t('prompts.form.titlePlaceholder')}
          required
        />
      </div>

      <div className="space-y-2">
        <Label htmlFor="content">{t('prompts.form.content')}</Label>
        <Textarea
          id="content"
          value={content}
          onChange={e => setContent(e.target.value)}
          placeholder={t('prompts.form.contentPlaceholder')}
          className="min-h-[200px] font-mono text-sm"
          required
        />
      </div>

      <div className="space-y-2">
        <Label>{t('prompts.form.modelType')}</Label>
        <Select value={selectValue} onValueChange={handleModelChange}>
          <SelectTrigger className="w-full">
            <SelectValue placeholder={t('prompts.form.modelTypePlaceholder')} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="__none__">
              <span className="text-muted-foreground">
                {t('prompts.form.modelTypeNone')}
              </span>
            </SelectItem>
            {MODEL_OPTIONS.map(model => (
              <SelectItem key={model} value={model}>
                {model}
              </SelectItem>
            ))}
            <SelectItem value="__other__">
              {t('prompts.form.modelTypeOther')}
            </SelectItem>
          </SelectContent>
        </Select>
        {isCustomModel && (
          <Input
            value={modelType}
            onChange={e => setModelType(e.target.value)}
            placeholder={t('prompts.form.modelTypeCustomPlaceholder')}
            autoFocus
          />
        )}
      </div>

      <div className="space-y-2">
        <Label>{t('prompts.form.labels')}</Label>
        <TagInput
          tags={tags}
          onTagsChange={setTags}
          placeholder={t('prompts.form.labelsPlaceholder')}
        />
      </div>

      <div className="flex gap-2 justify-end pt-2">
        <Button type="button" variant="outline" onClick={onDone}>
          {t('prompts.form.cancel')}
        </Button>
        <Button
          type="submit"
          disabled={isPending || !title.trim() || !content.trim()}
        >
          {t('prompts.form.save')}
        </Button>
      </div>
    </form>
  )
}
