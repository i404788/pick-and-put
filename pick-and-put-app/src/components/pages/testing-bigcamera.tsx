import { CaptureArgs, ImageEntry } from "@/bindings"
import { Button, Card, InputNumber } from "antd"
import { useState } from "react"
import { ImageEntryComp } from "../image-ref-image"
import { Api, unwrap } from "@/lib/api"
import { CaptureArgsController, useCaptureArgs } from "../capture-args"
import { CameraFilled } from "@ant-design/icons"
import { assert } from "@/lib/assert"
import { Minimap } from "../minimap"

export function TestingBigCamera({ api }: { api: Api }) {
  const [image, $image] = useState<ImageEntry>()

  const [loading, $loading] = useState(false)
  const [cArgs, $cArgs] = useCaptureArgs()
  const [x1, $x1] = useState<number>()
  const [y1, $y1] = useState<number>()
  const [x2, $x2] = useState<number>()
  const [y2, $y2] = useState<number>()

  async function submit() {
    try {
      $loading(true)
      assert(x1 !== undefined && y1 !== undefined, 'Required xy1')
      assert(x2 !== undefined && y2 !== undefined, 'Required xy2')
      const image = await api.camera.captureBig.query([x1, y1], [x2, y2], cArgs).then(unwrap)
      $image(image)
    } finally {
      $loading(false)
    }
  }


  return <Card className="col-span-2">
    <div className="grid grid-cols-2 gap-2">
      <InputNumber className="w-full!" prefix='x1:' value={x1} onChange={$x1} />
      <InputNumber className="w-full!" prefix='y1:' value={y1} onChange={$y1} />
      <InputNumber className="w-full!" prefix='x2:' value={x2} onChange={$x2} />
      <InputNumber className="w-full!" prefix='y2:' value={y2} onChange={$y2} />

      <div className="col-span-2">
        <CaptureArgsController args={cArgs} onChange={$cArgs} />
      </div>

      <Button loading={loading} onClick={submit} disabled={!x1 || !y1 || !x2 || !y2} icon={<CameraFilled />} className="col-span-2">
        Capture
      </Button>

      <div className="col-span-2">
        <Minimap />
      </div>





    </div>


    <ImageEntryComp entryId={image?.id} />
  </Card>

}