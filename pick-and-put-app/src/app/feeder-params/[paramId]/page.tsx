"use client";

import { Button, Card, Descriptions } from "antd";
import { useParams, useRouter } from "next/navigation";
import { useContext } from "react";
import { ApiContext } from "@/components/layouts/context-provider";
import { useApi } from "@/lib/use-api";

export default function TestingPage() {
  const id = useParams().paramId as string;

  return (
    <div className="grid justify-items-center">
      <FeederParams id={id} />
    </div>
  );
}

export function FeederParams(props: { id: string }) {
  const api = useContext(ApiContext);
  const { data: params } = useApi(api.db.feederParams.get, props.id);
  const router = useRouter();

  const val = (n?: number, suffix = " mm") => (n ? n + suffix : "-");

  if (!params) return <div>Loading...</div>;

  return (
    <Card
      title="Feeder Params"
      className="max-w-[800px]"
      extra={
        <Button
          color="primary"
          type="link"
          onClick={() => router.push(`/feeder-params/${props.id}/configure`)}
        >
          Configure
        </Button>
      }
    >
      <Descriptions
        items={[
          {
            label: "Width",
            children: val(params.width),
          },
          {
            label: "Length",
            children: val(params.height),
          },
          {
            label: "Height",
            children: val(params.zSize),
          },
          {
            label: "offset X",
            children: val(params.offsetX),
          },
          {
            label: "offset Y",
            children: val(params.offsetY),
          },
          {
            label: "offset Z",
            children: val(params.offsetZ),
          },
          {
            label: "Initial rotation",
            children: val(params.pickupRotation, "°"),
          },
          {
            label: "allowed_nozzle_ids",
            children: params.allowedNozzleIds?.join(", ") || "All",
            span: 2,
          },
        ]}
      />
    </Card>
  );
}
