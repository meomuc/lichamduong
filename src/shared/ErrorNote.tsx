import { CircleAlert, RotateCw } from "lucide-react";

type Props = { message: string; onRetry?: () => void };

export function ErrorNote({ message, onRetry }: Props) {
  return (
    <div role="alert" className="flex items-start gap-2 rounded-lg border border-red bg-paper p-2 text-red">
      <CircleAlert size={16} className="mt-0.5 shrink-0" aria-hidden />
      <p className="m-0 flex-1 break-words">{message}</p>
      {onRetry && (
        <button type="button" className="btn h-7" onClick={onRetry}>
          <RotateCw size={14} aria-hidden /> Thử lại
        </button>
      )}
    </div>
  );
}
