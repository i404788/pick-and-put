"use client";
import { Button, Empty, Spin } from "antd";
import Link from "next/link";
import { ActiveRun } from "@/bindings";
import { useApiContext } from "@/lib/api";
import { useApi } from "@/lib/use-api";

export default function Page() {
  const api = useApiContext();
  const { data: run, loading } = useApi(api.activeRun.get);

  if (loading) {
    return (
      <div className="flex h-[85svh] place-items-center place-content-center">
        <Spin />
      </div>
    );
  }

  if (run) {
    return <ActiveRunComponent run={run} />;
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

function ActiveRunComponent({ run }: { run: ActiveRun }) {
  return <div></div>;
}
