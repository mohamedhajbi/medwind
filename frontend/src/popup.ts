// Shows the wind at the place that was clicked.

import { type LngLat, type Map, Popup } from "maplibre-gl";
import { fetchWindPoint } from "./api";
import { formatWind } from "./format";
import { isInsideArea } from "./map";

export class WindPopup {
  // By default a map click closes the popup, even the click that just moved it.
  private readonly popup = new Popup({ closeOnClick: false });
  private request = new AbortController();
  private place: LngLat | undefined;

  constructor(
    map: Map,
    private hour: number,
  ) {
    this.popup.on("close", () => {
      this.place = undefined;
      this.request.abort();
    });
    map.on("click", (event) => {
      this.popup.setLngLat(event.lngLat).setText("Loading…").addTo(map);
      this.place = event.lngLat;
      void this.update();
    });
  }

  /** Also updates the popup that is open. */
  setHour(hour: number): void {
    this.hour = hour;
    void this.update();
  }

  private async update(): Promise<void> {
    if (!this.place) {
      return;
    }
    const { lat, lng } = this.place;
    if (!isInsideArea(lat, lng)) {
      this.popup.setText("No forecast here, outside the area");
      return;
    }

    // Cancels the previous request, so a slow answer never replaces a newer one.
    this.request.abort();
    this.request = new AbortController();
    const { signal } = this.request;
    try {
      const wind = await fetchWindPoint(lat, lng, this.hour, signal);
      this.popup.setText(formatWind(wind.speed, wind.direction));
    } catch (error) {
      if (!signal.aborted) {
        console.error(error);
        this.popup.setText("The wind is not available right now");
      }
    }
  }
}
