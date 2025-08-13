"use client";

// import { Spin } from "antd";
import { createContext, useEffect, useState } from "react";
import { type Api, create_api } from "@/lib/api";
import { initPxToMm } from "@/lib/from-px-to-mm";

export const ApiContext = createContext<Api>(null!);

export function ContextProvider(props: { children: React.ReactNode }) {
  const [api, $api] = useState<Api>(() => create_api());

  useEffect(() => void initPxToMm(api), [api]);

  return (
    <ApiContext value={api}>
      {props.children}
      {/* {false ? (
				<div className="flex h-[90svh] items-center justify-center">
					<Spin className="m-auto" size="large" />
				</div>
			) : (
				props.children
			)} */}
    </ApiContext>
  );
}
