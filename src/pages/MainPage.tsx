import { CapturePanel } from "@/features/capture/components/CapturePanel";

export function MainPage() {
  return (
    <div className="flex flex-col h-dvh w-full max-w-3xl mx-auto px-4 py-3.5 overflow-hidden">
      <CapturePanel />
    </div>
  );
}
