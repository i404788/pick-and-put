"use client";
import Card from "antd/es/card/Card";
import { useParams } from "next/navigation";
import { use } from "react";
import { ApiContext } from "@/components/layouts/context-provider";
import { useApi } from "@/lib/api";

export default function ProgramsPage() {
  const id = useParams().programDefId!.toString();
  const api = use(ApiContext);
  const { data: programDef } = useApi(api.db.programDefs.get, id);

  if (!programDef) {
    return <div>loading</div>;
  }

  return (
    <div className="grid gap-4">
      <Card title={programDef.name}></Card>
    </div>
  );
}
