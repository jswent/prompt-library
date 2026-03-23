import { useTranslation } from 'react-i18next'
import { Pencil, Trash2, Copy, RotateCcw } from 'lucide-react'
import { toast } from 'sonner'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '@/components/ui/alert-dialog'
import {
  useDeletePrompt,
  useRestorePrompt,
  usePermanentlyDeletePrompt,
} from '@/services/prompts'
import type { Prompt } from '@/lib/tauri-bindings'

interface PromptDetailProps {
  prompt: Prompt
  onEdit: () => void
  onDeleted: () => void
  isTrashView?: boolean
}

export function PromptDetail({
  prompt,
  onEdit,
  onDeleted,
  isTrashView = false,
}: PromptDetailProps) {
  const { t } = useTranslation()
  const deletePrompt = useDeletePrompt()
  const restorePrompt = useRestorePrompt()
  const permanentlyDelete = usePermanentlyDeletePrompt()

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(prompt.content)
      toast.success(t('prompts.copySuccess'))
    } catch {
      toast.error('Failed to copy')
    }
  }

  const handleSoftDelete = () => {
    deletePrompt.mutate(prompt.id, { onSuccess: onDeleted })
  }

  const handleRestore = () => {
    restorePrompt.mutate(prompt.id, { onSuccess: onDeleted })
  }

  const handlePermanentDelete = () => {
    permanentlyDelete.mutate(prompt.id, { onSuccess: onDeleted })
  }

  return (
    <div className="flex flex-col gap-4 p-4">
      <div className="flex items-start justify-between gap-4">
        <div className="min-w-0">
          <h2 className="text-xl font-semibold truncate">{prompt.title}</h2>
          <div className="flex items-center gap-2 mt-1 text-sm text-muted-foreground">
            {prompt.model_type && (
              <Badge variant="outline">{prompt.model_type}</Badge>
            )}
            <span>{new Date(prompt.updated_at).toLocaleDateString()}</span>
          </div>
        </div>

        <div className="flex gap-1 shrink-0">
          <Button variant="ghost" size="icon" onClick={handleCopy}>
            <Copy className="size-4" />
          </Button>

          {isTrashView ? (
            <>
              <Button variant="ghost" size="icon" onClick={handleRestore}>
                <RotateCcw className="size-4" />
              </Button>
              <AlertDialog>
                <AlertDialogTrigger asChild>
                  <Button variant="ghost" size="icon">
                    <Trash2 className="size-4" />
                  </Button>
                </AlertDialogTrigger>
                <AlertDialogContent>
                  <AlertDialogHeader>
                    <AlertDialogTitle>
                      {t('prompts.deletePermanently')}
                    </AlertDialogTitle>
                    <AlertDialogDescription>
                      {t('prompts.permanentDeleteConfirmDescription')}
                    </AlertDialogDescription>
                  </AlertDialogHeader>
                  <AlertDialogFooter>
                    <AlertDialogCancel>
                      {t('prompts.form.cancel')}
                    </AlertDialogCancel>
                    <AlertDialogAction onClick={handlePermanentDelete}>
                      {t('prompts.deletePermanently')}
                    </AlertDialogAction>
                  </AlertDialogFooter>
                </AlertDialogContent>
              </AlertDialog>
            </>
          ) : (
            <>
              <Button variant="ghost" size="icon" onClick={onEdit}>
                <Pencil className="size-4" />
              </Button>
              <AlertDialog>
                <AlertDialogTrigger asChild>
                  <Button variant="ghost" size="icon">
                    <Trash2 className="size-4" />
                  </Button>
                </AlertDialogTrigger>
                <AlertDialogContent>
                  <AlertDialogHeader>
                    <AlertDialogTitle>
                      {t('prompts.deleteConfirm')}
                    </AlertDialogTitle>
                    <AlertDialogDescription>
                      {t('prompts.deleteConfirmDescription')}
                    </AlertDialogDescription>
                  </AlertDialogHeader>
                  <AlertDialogFooter>
                    <AlertDialogCancel>
                      {t('prompts.form.cancel')}
                    </AlertDialogCancel>
                    <AlertDialogAction onClick={handleSoftDelete}>
                      {t('prompts.deletePrompt')}
                    </AlertDialogAction>
                  </AlertDialogFooter>
                </AlertDialogContent>
              </AlertDialog>
            </>
          )}
        </div>
      </div>

      {prompt.labels.length > 0 && (
        <div className="flex flex-wrap gap-1">
          {prompt.labels.map(label => (
            <Badge key={label} variant="secondary">
              {label}
            </Badge>
          ))}
        </div>
      )}

      <div className="rounded-md border bg-muted/50 p-4">
        <pre className="whitespace-pre-wrap font-mono text-sm leading-relaxed">
          {prompt.content}
        </pre>
      </div>
    </div>
  )
}
