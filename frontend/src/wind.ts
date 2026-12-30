// The moving particles that show the wind.

import { MapLibreOverlay } from "@deck.gl/maplibre";
import type { Device, Texture } from "@luma.gl/core";
import type { Map } from "maplibre-gl";
import { WindParticleLayer } from "maplibre-gl-wind";
import { MAX_SPEED, SPEED_COLORS } from "./colors";
import { FRAME_RANGE } from "./frames";
import { AREA } from "./map";

const PHONE_WIDTH = 700;
// The layer restarts all particles when it gets a new list, so keep the same one.
const COLOR_RAMP = SPEED_COLORS.map(({ speed, rgb }): [number, [number, number, number, number]] => [
  speed / MAX_SPEED,
  [...rgb, 255],
]);

export class WindView {
  private readonly overlay: MapLibreOverlay;
  private readonly labelLayer: string | undefined;
  private device: Device | undefined;
  private texture: Texture | undefined;
  private frame: ImageData | undefined;
  private numParticles = window.innerWidth < PHONE_WIDTH ? 2000 : 5000;

  constructor(map: Map) {
    this.labelLayer = map.getStyle().layers.find((layer) => layer.type === "symbol")?.id;
    this.overlay = new MapLibreOverlay({
      interleaved: true,
      onDeviceInitialized: (device) => {
        this.device = device;
        this.draw();
      },
    });
    map.addControl(this.overlay);
  }

  /** Changes the wind. The particles keep moving from where they are. */
  show(frame: ImageData): void {
    this.frame = frame;
    this.draw();
  }

  hide(): void {
    this.frame = undefined;
    this.draw();
  }

  /** Returns false when there are already too few particles to remove more. */
  useFewerParticles(): boolean {
    if (this.numParticles < 1000) {
      return false;
    }
    this.numParticles = Math.round(this.numParticles / 4);
    this.draw();
    return true;
  }

  private draw(): void {
    if (!this.device) {
      return; // Runs again when the graphics device is ready.
    }
    if (!this.frame) {
      this.overlay.setProps({ layers: [] });
      return;
    }

    const { width, height, data } = this.frame;
    if (!this.texture) {
      this.texture = this.device.createTexture({
        width,
        height,
        format: "rgba8unorm",
        sampler: {
          minFilter: "linear",
          magFilter: "linear",
          addressModeU: "clamp-to-edge",
          addressModeV: "clamp-to-edge",
        },
      });
    }
    // Same texture, new content: a new texture would restart all the particles.
    this.texture.writeData(data);

    // The first and last points are pixel centres, but the layer needs the pixel edges.
    const halfX = (AREA.east - AREA.west) / (width - 1) / 2;
    const halfY = (AREA.north - AREA.south) / (height - 1) / 2;
    this.overlay.setProps({
      layers: [
        new WindParticleLayer({
          id: "wind",
          image: this.texture,
          bounds: [
            AREA.west - halfX,
            AREA.south - halfY,
            AREA.east + halfX,
            AREA.north + halfY,
          ],
          imageUnscale: FRAME_RANGE,
          numParticles: this.numParticles,
          maxAge: 50,
          speedFactor: 10,
          width: 1.5,
          speedRange: [0, MAX_SPEED],
          colorRamp: COLOR_RAMP,
          // Draws the particles under the place names.
          beforeId: this.labelLayer,
        }),
      ],
    });
  }
}
