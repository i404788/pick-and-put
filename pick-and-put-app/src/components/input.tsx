import { Input, InputNumber, type InputNumberProps, type InputProps } from "antd";
import React from "react";

export interface SimpleInputProps<T> {
  className?: string;
  label: string | React.ReactNode;
  hint?: string;
  onValue?: (value: T) => void;
}

export function SimpleInput(props: SimpleInputProps<string> & InputProps) {
  const { className = "", children, label, onChange, onValue, ...other } = props;

  return (
    <div className={`w-full grid ${className ?? ""}`}>
      <span className="text-gray-700">{label}</span>
      {children ?? (
        <Input
          {...other}
          onChange={(v) => onValue?.(String(v.target.value)) && onChange?.(v)}
        />
      )}
    </div>
  );
}

export function SimpleInputNumber(props: SimpleInputProps<number> & InputNumberProps) {
  const { className = "", children, label, hint, onChange, onValue, ...other } = props;

  return (
    <div className={`w-full grid content-start ${className ?? ""}`}>
      <span className="text-gray-700 ml-0.5">{label}</span>
      {children ?? (
        <InputNumber
          className="w-full!"
          onChange={(v) => onValue?.(Number(v)) && onChange?.(v)}
          {...other}
        />
      )}
      <span className="text-gray-500 ml-0.5">{hint}</span>
    </div>
  );
}

export function SimpleWrap(
  props: Omit<SimpleInputProps<never>, "onValue"> & { children?: React.ReactNode },
) {
  const { className = "", label, hint, children } = props;

  return (
    <div className={`w-full grid content-start ${className ?? ""}`}>
      <span className="text-gray-700 ml-0.5">{label}</span>
      {children}
      <span className="text-gray-500 ml-0.5">{hint}</span>
    </div>
  );
}
