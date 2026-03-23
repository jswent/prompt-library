import { useTranslation } from 'react-i18next'
import { Plus } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { ScrollArea } from '@/components/ui/scroll-area'
import { Skeleton } from '@/components/ui/skeleton'
import { cn } from '@/lib/utils'
import type { Prompt } from '@/lib/tauri-bindings'

interface PromptListProps {
  prompts: Prompt[]
  isLoading: boolean
  selectedId: number | null
  onSelect: (id: number) => void
  onCreate: () => void
  labels: string[]
  activeFilters: string[]
  onToggleFilter: (label: string) => void
  title: string
  showCreate: boolean
}

export function PromptList({
  prompts,
  isLoading,
  selectedId,
  onSelect,
  onCreate,
  labels,
  activeFilters,
  onToggleFilter,
  title,
  showCreate,
}: PromptListProps) {
  const { t } = useTranslation()

  return (
    <div className="flex h-full flex-col border-r">
      <div className="flex items-center justify-between border-b px-3 py-2">
        <h2 className="text-sm font-semibold truncate">{title}</h2>
        {showCreate && (
          <Button variant="ghost" size="icon" onClick={onCreate}>
            <Plus className="size-4" />
          </Button>
        )}
      </div>

      {showCreate && labels.length > 0 && (
        <div className="flex flex-wrap gap-1 border-b px-3 py-2">
          {labels.map(label => (
            <Badge
              key={label}
              variant={activeFilters.includes(label) ? 'default' : 'outline'}
              className="cursor-pointer text-xs"
              onClick={() => onToggleFilter(label)}
            >
              {label}
            </Badge>
          ))}
        </div>
      )}

      <ScrollArea className="flex-1">
        {isLoading ? (
          <div className="space-y-2 p-3">
            {Array.from({ length: 5 }).map((_, i) => (
              <Skeleton key={i} className="h-16 w-full rounded-md" />
            ))}
          </div>
        ) : prompts.length === 0 ? (
          <div className="p-6 text-center text-sm text-muted-foreground">
            {t('prompts.noPrompts')}
          </div>
        ) : (
          <div className="flex flex-col">
            {prompts.map(prompt => (
              <button
                key={prompt.id}
                onClick={() => onSelect(prompt.id)}
                className={cn(
                  'flex flex-col gap-1 border-b px-3 py-2 text-start transition-colors hover:bg-accent/50',
                  selectedId === prompt.id && 'bg-accent'
                )}
              >
                <span className="text-sm font-medium truncate">
                  {prompt.title}
                </span>
                {prompt.model_type && (
                  <Badge
                    variant="outline"
                    className="text-[10px] px-1 py-0 w-fit"
                  >
                    {prompt.model_type}
                  </Badge>
                )}
                <span className="text-xs text-muted-foreground line-clamp-2">
                  {prompt.content}
                </span>
              </button>
            ))}
          </div>
        )}
      </ScrollArea>
    </div>
  )
}
