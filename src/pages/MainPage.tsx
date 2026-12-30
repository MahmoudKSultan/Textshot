import { CapturePanel } from "@/features/capture/components/CapturePanel";

export function MainPage() {
  return (
    <div className="flex flex-col h-dvh w-full bg-ts-surface text-ts-ink overflow-hidden">
      <CapturePanel />
    </div>
  );
}
