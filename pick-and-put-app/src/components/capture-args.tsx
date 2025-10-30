import { Checkbox, Slider } from "antd";
import { useState } from "react";
import type { CaptureArgs as Type } from "@/bindings";

export const DEFAULT_CAPTURE_ARGS = {
  brightness_prec: 0.5,
  flash_inner: true,
  flash_middle: true,
  flash_outer: true,
};

export function useCaptureArgs(): [Type, (args: Type) => void] {
  const [args, setArgs] = useState<Type>(DEFAULT_CAPTURE_ARGS);

  return [args, setArgs];
}

export function CaptureArgsController(props: { args: Type; onChange: (args: Type) => void }) {
  const { args, onChange } = props;

  return (
    <div className="grid gap-2">
      <Slider
        min={1}
        max={100}
        value={args.brightness_prec ? args.brightness_prec * 100 : 50}
        onChange={(value) => onChange({ ...args, brightness_prec: value / 100 })}
      />

      <Checkbox
        checked={args.flash_inner}
        onChange={(e) => onChange({ ...args, flash_inner: e.target.checked })}
      >
        Inner flash
      </Checkbox>
      <Checkbox
        checked={args.flash_middle}
        onChange={(e) => onChange({ ...args, flash_middle: e.target.checked })}
      >
        Middle flash
      </Checkbox>
      <Checkbox
        checked={args.flash_outer}
        onChange={(e) => onChange({ ...args, flash_outer: e.target.checked })}
      >
        Outer flash
      </Checkbox>
    </div>
  );
}
