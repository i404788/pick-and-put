"use client"

import { Feeder } from "@/bindings"
import { SimpleInput, SimpleInputNumber, SimpleWrap } from "@/components/input"
import { useApiContext, useFn } from "@/lib/api"
import { useApi } from "@/lib/use-api"
import { usePartialState } from "@/lib/use-partial-state"
import { Card, Select } from "antd"
import { ulid } from "ulid"

export default function SetupTray() {
  const { value, update: $value } = usePartialState<Feeder>({
    id: ulid(),
    name: '',
    behaviour: { Tray: null! },
    namespace: 'Tray',
    origin: { c: 0, position: { x: 100, y: 450, z: 0 } }
  })
  const api = useApiContext()
  const { data: trays } = useApi(api.db.trays.getAll)

  const options = trays?.map(t => ({
    value: t.id,
    label: <div className="grid gap-1 justify-center" style={{ gridTemplateColumns: '1fr 72px 72px 72px' }}>
      <div>{t.name}</div>
      <div>{t.slotCountX} x {t.slotDeltaX}mm</div>
      <div>{t.slotCountY} x {t.slotDeltaY}mm</div>
      <div>{t.slotCountX * t.slotCountY} slots</div>
    </div>
  }))

  return <div className="max-w-2xl mx-auto grid gap-4">
    <Card>
      <div className="grid grid-cols-2 gap-2">
        <SimpleWrap label='Tray' className="col-span-2">
          <Select options={options} />
        </SimpleWrap>


        <SimpleInput label="Feeder name" value={value.name} onValue={name => $value({ name })} />
        <SimpleInput label="Namespace" value={value.namespace} onValue={namespace => $value({ namespace })} />
        <SimpleInputNumber label="First pickup x" min={0} max={600} value={value.origin.position.x} onValue={x => $value({ origin: { position: { x } } })} />
        <SimpleInputNumber label="First pickup y" min={0} max={600} value={value.origin.position.y} onValue={y => $value({ origin: { position: { y } } })} />

      </div>
    </Card>
  </div>
}