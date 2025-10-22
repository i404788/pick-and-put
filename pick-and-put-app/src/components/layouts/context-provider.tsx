"use client";

// import { Spin } from "antd";
import { createContext, useEffect, useState } from "react";
import { type Api, create_api } from "@/lib/api";
import { initPxToMm } from "@/lib/from-px-to-mm";
import { Spin } from "antd";

export const ApiContext = createContext<Api>(null!);

export function ContextProvider(props: { children: React.ReactNode }) {
  const [api, $api] = useState<Api>(() => create_api());
  const [loading, $loading] = useState(true);

  useEffect(() => void init().finally(() => $loading(false)), [api])

  async function init() {
    console.log('no')
    await initPxToMm(api);
    console.log('he')
  }


  return (
    <ApiContext value={api}>
      {loading ? (
        <Spin size="large" fullscreen tip="Connecting to machine..." />
      ) : (
        props.children
      )}
    </ApiContext>
  );
}
