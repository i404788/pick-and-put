"use client";

import { Button, Card, Select } from "antd";
import { useRouter } from "next/navigation";
import { Rect } from "react-konva";
import { ulid } from "ulid";
import type { Feeder } from "@/bindings";
import { SimpleInput, SimpleInputNumber, SimpleWrap } from "@/components/input";
import { Minimap } from "@/components/minimap/minimap";
import { MINIMAP_CONSTS, UseMinimapApi } from "@/components/minimap/use-minimap";
import { unwrap, useApiContext, useFn } from "@/lib/api";
import { repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";
import { usePartialState } from "@/lib/use-partial-state";

export default function SetupTray() {
  const { value, update: $value } = usePartialState<Feeder>({
    id: ulid(),
    name: "Tray ...",
    behaviour: {
      kind: "Tray",
      tray_id: null!,
      filled_slots: [],
    },
    namespace: "Tray",
    origin: {
      c: 0,
      position: {
        x: 0,
        y: MINIMAP_CONSTS.TRAY_WASTE_Y - 10,
        z: 0,
      },
    },
  });

  const router = useRouter();
  const api = useApiContext();
  const { data: trays } = useApi(api.db.trays.getAll);
  const { run: submit, running: submitting } = useFn(async () => {
    await api.db.feeders.set.mutate(value.id, value).then(unwrap);
    router.push(`/feeders/${value.id}`);
  });

  const options = trays?.map((t) => ({
    value: t.id,
    label: (
      <div
        className="grid gap-1 justify-center"
        style={{ gridTemplateColumns: "1fr 72px 72px 72px" }}
      >
        <div>{t.name}</div>
        <div>
          {t.slotCountX} x {t.slotDeltaX}mm
        </div>
        <div>
          {t.slotCountY} x {t.slotDeltaY}mm
        </div>
        <div>{t.slotCountX * t.slotCountY} slots</div>
      </div>
    ),
  }));

  const minimap = UseMinimapApi();
  const selectedTray = trays?.find(
    (t) => value.behaviour.kind === "Tray" && t.id === value.behaviour.tray_id,
  );

  return (
    <div className="max-w-2xl mx-auto grid gap-4">
      <Card>
        <div className="grid grid-cols-2 gap-2">
          <SimpleWrap
            label="Tray"
            className="col-span-2"
          >
            <Select
              options={options}
              onSelect={(tray_id) => $value({ behaviour: { tray_id } })}
            />
          </SimpleWrap>
          <SimpleInput
            label="Feeder name"
            value={value.name}
            onValue={(name) => $value({ name })}
          />
          <SimpleInput
            label="Namespace"
            value={value.namespace}
            onValue={(namespace) => $value({ namespace })}
            disabled
          />
          <SimpleInputNumber
            label="First pickup x"
            min={-100}
            max={600}
            value={value.origin.position.x}
            onValue={(x) => $value({ origin: { position: { x } } })}
          />
          <SimpleInputNumber
            label="First pickup y"
            min={-100}
            max={600}
            value={value.origin.position.y}
            onValue={(y) => $value({ origin: { position: { y } } })}
          />

          <div className="flex justify-end col-span-2">
            <Button
              onClick={submit}
              loading={submitting}
              type="primary"
            >
              Submit
            </Button>
          </div>
        </div>
      </Card>

      {selectedTray && (
        <Minimap
          minimap={minimap}
          objects={[
            {
              key: "tray",
              xMm: value.origin.position.x,
              yMm: value.origin.position.y,
              width: selectedTray.slotCountX * selectedTray.slotDeltaX,
              height: selectedTray.slotCountY * selectedTray.slotDeltaY,
              move: (x, y) => {
                $value({ origin: { position: { x, y } } });
              },

              build: (obj) => (
                <>
                  {repeat(selectedTray.slotCountY).map((y) =>
                    repeat(selectedTray.slotCountX).map((x) => (
                      <Rect
                        key={x}
                        x={(x - 1) * selectedTray.slotDeltaX}
                        y={(y - 1) * selectedTray.slotDeltaY}
                        width={selectedTray.slotDeltaX}
                        height={selectedTray.slotDeltaY}
                        stroke={"red"}
                        strokeWidth={0.5}
                      />
                    )),
                  )}
                </>
              ),
            },
          ]}
        />
      )}
    </div>
  );
}
