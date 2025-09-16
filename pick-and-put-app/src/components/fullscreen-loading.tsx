import { Spin } from "antd";

export function FullscreenLoading() {
  return (
    <div className="flex place-items-center place-content-center h-[88svh]">
      <Spin />
    </div>
  );
}
