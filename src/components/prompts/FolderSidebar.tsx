import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { FolderIcon, Library, Plus, Trash2 } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { ScrollArea } from '@/components/ui/scroll-area'
import { Separator } from '@/components/ui/separator'
import { cn } from '@/lib/utils'
import {
  useFolders,
  useCreateFolder,
  useDeleteFolder,
} from '@/services/folders'
import { usePrompts } from '@/services/prompts'
import type { SidebarView } from './PromptLibrary'

interface FolderSidebarProps {
  sidebarView: SidebarView
  onViewChange: (view: SidebarView) => void
}

export function FolderSidebar({
  sidebarView,
  onViewChange,
}: FolderSidebarProps) {
  const { t } = useTranslation()
  const { data: folders = [] } = useFolders()
  const { data: allPrompts = [] } = usePrompts(undefined, undefined, false)
  const { data: deletedPrompts = [] } = usePrompts(undefined, undefined, true)
  const createFolder = useCreateFolder()
  const deleteFolder = useDeleteFolder()
  const [isCreating, setIsCreating] = useState(false)
  const [newName, setNewName] = useState('')

  const handleCreateFolder = () => {
    if (newName.trim()) {
      createFolder.mutate(
        { name: newName.trim() },
        {
          onSuccess: () => {
            setNewName('')
            setIsCreating(false)
          },
        }
      )
    }
  }

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter') {
      handleCreateFolder()
    } else if (e.key === 'Escape') {
      setIsCreating(false)
      setNewName('')
    }
  }

  return (
    <div className="flex h-full flex-col">
      <ScrollArea className="flex-1">
        <div className="flex flex-col py-1">
          {/* All Prompts */}
          <button
            onClick={() => onViewChange({ type: 'all-prompts' })}
            className={cn(
              'flex items-center gap-2 px-3 py-1.5 text-sm transition-colors hover:bg-accent/50',
              sidebarView.type === 'all-prompts' && 'bg-accent font-medium'
            )}
          >
            <Library className="size-4 shrink-0" />
            <span className="truncate">{t('folders.allPrompts')}</span>
            <span className="ml-auto text-xs text-muted-foreground">
              {allPrompts.length}
            </span>
          </button>

          <Separator className="my-1" />

          {/* Folders */}
          {folders.map(folder => (
            <button
              key={folder.id}
              onClick={() =>
                onViewChange({
                  type: 'folder',
                  folderId: folder.id,
                  folderName: folder.name,
                })
              }
              onContextMenu={e => {
                e.preventDefault()
                if (confirm(t('folders.deleteConfirm'))) {
                  deleteFolder.mutate(folder.id)
                }
              }}
              className={cn(
                'flex items-center gap-2 px-3 py-1.5 text-sm transition-colors hover:bg-accent/50',
                sidebarView.type === 'folder' &&
                  sidebarView.folderId === folder.id &&
                  'bg-accent font-medium'
              )}
            >
              <FolderIcon className="size-4 shrink-0" />
              <span className="truncate">{folder.name}</span>
              <span className="ml-auto text-xs text-muted-foreground">
                {folder.prompt_count}
              </span>
            </button>
          ))}

          {/* New folder inline input */}
          {isCreating && (
            <div className="px-3 py-1">
              <Input
                value={newName}
                onChange={e => setNewName(e.target.value)}
                onKeyDown={handleKeyDown}
                onBlur={() => {
                  if (!newName.trim()) setIsCreating(false)
                }}
                placeholder={t('folders.defaultName')}
                className="h-7 text-sm"
                autoFocus
              />
            </div>
          )}

          <Separator className="my-1" />

          {/* Recently Deleted */}
          <button
            onClick={() => onViewChange({ type: 'recently-deleted' })}
            className={cn(
              'flex items-center gap-2 px-3 py-1.5 text-sm transition-colors hover:bg-accent/50',
              sidebarView.type === 'recently-deleted' && 'bg-accent font-medium'
            )}
          >
            <Trash2 className="size-4 shrink-0" />
            <span className="truncate">{t('folders.recentlyDeleted')}</span>
            {deletedPrompts.length > 0 && (
              <span className="ml-auto text-xs text-muted-foreground">
                {deletedPrompts.length}
              </span>
            )}
          </button>
        </div>
      </ScrollArea>

      {/* New Folder button pinned to bottom */}
      <div className="border-t p-2">
        <Button
          variant="ghost"
          size="sm"
          className="w-full justify-start gap-2 text-sm"
          onClick={() => setIsCreating(true)}
        >
          <Plus className="size-4" />
          {t('folders.newFolder')}
        </Button>
      </div>
    </div>
  )
}
