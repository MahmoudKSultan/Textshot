import { CapturePanel } from "@/features/capture/components/CapturePanel";

export function MainPage() {
  return (
    <div className="flex flex-col h-dvh w-full max-w-2xl mx-auto px-4 py-3 overflow-hidden">
      <CapturePanel />
    </div>
  );
}
