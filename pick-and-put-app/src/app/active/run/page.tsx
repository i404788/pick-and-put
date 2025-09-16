"use client";
import { Button, Empty, Spin } from "antd";
import Link from "next/link";
import { ActiveRun } from "@/bindings";
import { FullscreenLoading } from "@/components/fullscreen-loading";
import { Api, useApiContext } from "@/lib/api";
import { useApi } from "@/lib/use-api";
import { useApiSub } from "@/lib/use-api-sub";
import { CurrentRun } from "./current-run";

export default function Page() {
  const api = useApiContext();
  const { data: run } = useApiSub(api.activeRun.sub);

  if (run) {
    return (
      <CurrentRun
        api={api}
        run={run}
      />
    );
  }

  return (
    <div className="mt-[30svh]">
      <Empty description="No active runs yet">
        <Link href="/active/run/start">
          <Button type="primary">Start one</Button>
        </Link>
      </Empty>
    </div>
  );
}
