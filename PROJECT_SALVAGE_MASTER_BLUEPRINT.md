# PROJECT SALVAGE — MASTER ARCHITECTURAL & ENGINEERING SPECIFICATION
**Document Revision:** v1.0 (Locked-In Dry Solid-State Vortex Architecture)  
**Design Standard:** Heavy-Duty / Century-Scale Service Life (`100+ Year` Structural & Electrical Horizon)  
**System Topology:** 6-Tier Chronological Aero-Mesh Vortex Tower + 32-Bay Coupled Mobile/Tablet ARM/NPU Side-Tower

---

## 1. Core Engineering Philosophy & Design Tenets
Project Salvage rejects planned obsolescence, disposable consumer compute cycles, and volatile lithium-ion chemistry. Every mechanical joint, electrical bus, and thermal path is engineered to outlast conventional commercial server hardware by orders of magnitude:

1. **100% Dry, Solid-State Thermal Architecture:** Zero liquid loops, pumps, hoses, or leak paths. All heat extraction relies on a **negative-pressure upward helical vortex chimney**, passive Coanda stator PCB geometry, canted recessed booster fans, vertical-fin copper twin-tower heatsinks, and optional solid-state thermoelectric (`Bi₂Te₃`) waste-heat harvesting.
2. **Century-Grade Heavy-Duty Interconnects:** Consumer ribbon cables, fragile plastic latches, and wet electrolytic capacitors are eliminated. Power distribution uses bolted solid copper bus bars (`48V_BULK`), Belleville spring washers, gold-plated blind-mate blade/pogo contacts (`50,000+` mating cycles), and derated solid-polymer / film capacitor stages running at `< 45%` rated load.
3. **Zero Lithium-Ion Chemistry:** Salvaged smartphones, tablets, and laptops never retain volatile lithium-ion cells. All mobile nodes run on direct regulated DC power fed through harvested OEM Battery Management System (`BMS`) protection strips, permanently eliminating swelling, thermal runaway, and dead-battery boot locks.
4. **Chronological Silicon Preservation (Bottom-to-Top):** Hardware is arranged vertically from oldest/lowest-wattage at the cool intake base to highest-wattage modern silicon directly beneath the top vacuum extractor hood—protecting fragile vintage capacitors and mechanical hard drives while evacuating extreme modern thermal plumes immediately.

---

## 2. The Aero-Mesh Motherboard (`508 mm × 508 mm` / `20" × 20"`)
Every horizontal tier in the main tower shares a standardized `508.0 mm × 508.0 mm × 2.4 mm` (`20.0" × 20.0"`) high-Tg `FR-408HR` substrate with `2 oz` outer / `1 oz` inner copper planes, matte black solder mask, and Electroless Nickel Immersion Gold (`ENIG`) finish.

### 2.1 Concentric Radial Thermal & Structural Zones
To turn the motherboard itself into a passive aerodynamic stator and rigid structural truss, component placement follows a strict radial thermal inversion:

* **Zone 1 — Central Vortex Eye (`Ø 130.0 mm` Open Bore at `X = 254 mm, Y = 254 mm`):**
  * Aligned vertically across all 6 decks to form the low-pressure core of the rising thermal column.
  * Ringed by a `4.0 mm` exposed ENIG ground bus and `8×` M3 mounting bosses.
* **Zone 2 — Inner High-Heat CPU Ring (`R = 95.0 mm` from Center — `4×` Era CPUs):**
  * Four CPU carrier sockets (`N, S, E, W` positions) mounted directly over intersecting gold-plated geodesic spiral ribs around the central eye.
  * Topped with vertical-fin copper twin-tower heatsinks (`35 mm`–`85 mm` height depending on tier) so rising vortex air scours heat directly into the central chimney.
* **Zone 3 — Middle High-Heat GPU Ring (`R = 165.0 mm` from Center — `4×` Upright Era GPUs):**
  * Positioned radially directly behind each inner CPU bay (`4` paired `CPU ↔ GPU` compute nodes per deck) while remaining inside the perforated spiral mesh zone.
  * Uses upright vertical expansion slots (`ISA / VLB / AGP / PCI / PCIe x16` per generation) with consumer GPU plastic shrouds stripped down to bare vertical copper heatpipes and fins.
  * Short local bus bridges (`< 70 mm` trace length) link each CPU directly to its era-matched GPU across two geodesic ribs via local micro-FPGA protocol translators.
* **Zone 4 — Mid-Mesh Recessed Vortex Boosters (`4×` Canted Fans at `NE, NW, SE, SW`):**
  * Four `70 mm × 15 mm` or `80 mm × 15 mm` high-static-pressure PWM fans flush-mounted inside `Ø 72.0 mm` stepped CNC pockets (`1.2 mm` Z-depth ledge).
  * Seated on **`18°` canted silicone/aluminum shrouds** aligned with the spiral tangent to re-energize rotational angular momentum upward across every tier.
* **Zone 5 — Solid Low-Heat Outer Perimeter (`R > 210.0 mm`):**
  * Houses low-wattage hardware (`5W–35W`): stripped smartphone SoC satellites, ARM/NPU blades, legacy DSP/I/O controllers, `48V→12V/5V/3.3V` derated VRM stages, and the `SPY` (`I3C / CAN-FD`) telemetry node.
  * Sits in the coolest incoming perimeter boundary layer, isolated from central CPU/GPU plume radiation.

### 2.2 Logarithmic-Spiral Geodesic Truss & Coanda CNC Milling Spec
* **Structural Geometry:** Twin opposing logarithmic-spiral ribs (`5.5 mm` width) form a triangulated web across the `508 mm × 508 mm` board—reducing substrate mass by **~42%** while transferring heavy copper heatsink clamping loads radially out to the four corner bus pillars without torsional flex. Internal `2 oz` copper planes inside the ribs carry `48V_BULK` and `GND`.
* **Two-Pass Asymmetric CNC Beveling (Passive Coanda Stator):**
  * **Bottom Intake (`45°` Bell-Mouth Chamfer):** Milled around the bottom edge of every spiral slot to capture rising air with minimal entrance drag and accelerate it through the narrow `11.0 mm` slot throat (`Venturi effect`).
  * **Top Exhaust (`30°` Asymmetric Trailing-Edge Bevel):** Milled only along the trailing tangential edge of each spiral rib. Rising air hugs the angled face via the **Coanda effect**, deflecting vertically rising airflow sideways by **`18°–22°`** into the rotational vortex even when booster fans are idling.

---

## 3. Main 6-Tier Chronological Vortex Tower (`880 mm` / `34.6"` Total Height)

### 3.1 Four Corner Structural Bus Pillars (`30 mm × 30 mm` Extruded Aluminum + Copper/Optical Spine)
* **Vertical Deck Pitch:** `115.0 mm` (`4.53"`) center-to-center across 6 tiers (`690 mm` active stack height + `75 mm` sub-base intake skirt + `115 mm` top vacuum/TEG hood).
* **Pillar NE & NW (Power Spine):** Laminated `48V_BULK` (`100A` continuous rated) and `12V_AUX / 5V_STANDBY` solid copper bus bars with bolted gold-plated corner deck tabs (`35 mm × 35 mm` pads with `4×` M5 bolts + Belleville washers per corner).
* **Pillar SE & SW (Data & Deterministic Control Spine):** Shielded high-speed differential `SerDes` trunks, blind-mate optical ferrule risers (reserved for 2030s–2060s bandwidth upgrades), `100 MHz HCSL` master reference clock lines, and the deterministic `SPY` (`I3C / CAN-FD`) management bus.
* **Enclosure Draft Sleeve:** `3.0 mm` clear polycarbonate or tempered glass side panels slotted into the T-slot pillar channels to seal the negative-pressure vortex column.

### 3.2 Chronological Tier-by-Tier Breakdown (Bottom to Top)

| Tier | Elevation | Layer Designation | Hardware Configuration | Thermal & Electrical Role |
| :--- | :--- | :--- | :--- | :--- |
| **Sub-Base** | `0 – 75 mm` | **Power & Vortex Intake Skirt** | Dual-redundant `48V` bulk PSUs (`2400W–3000W`), main breaker, EMI filter, and **`22°` tangential swirl intake louvers**. | Anchors center of gravity at floor level. PSU cooling airflow is ducted laterally out the sides so incoming vortex air enters Deck 0 at pure room ambient (`~21 °C`). |
| **Deck 0** | `+115 mm` | **Orchestrator & Storage Vault Plate** | Master deterministic Orchestrator core, `SerDes`/optical crossbar, `SPY` (`I3C/CAN`) supervisor, eFuse matrix, and **Sorbothane-isolated `HDD` cage + `NVMe` bank**. | Coldest intake air (`21 °C–22 °C`) and lowest mechanical vibration protect spinning hard drive bearings (`< 40 °C` operating temp) and master clock stability. |
| **Deck 1** | `+230 mm` | **1980s–1990s Vintage Silicon Layer** | `4×` 486 / Socket 7 / Slot 1 CPUs + `4×` upright `ISA / VLB / PCI / 3dfx` accelerators + local `5V↔3.3V` level-shifting FPGA bus bridges. | Low heat output (`~350W`); receives `22 °C–24 °C` cool air to protect aging electrolytic capacitors and lower-TjMax ceramic packages (`75 °C–85 °C` ceiling). |
| **Deck 2** | `+345 mm` | **The Laptop Layer (2000s–2020s Mobile)** | `4×` stripped laptop motherboards (Dell Vostro 3550 + peers) on inner M2.5/M3 standoff matrix + `4×` MXM/eGPU modules + `4×` stripped phones on outer perimeter. | Medium heat (`~1,000W`); programmable `48V→11.1V–20.0V` buck regulators emulate laptop battery packs; `M.2 / Mini-PCIe` adapters provide direct PCIe lanes to the Orchestrator. |
| **Deck 3** | `+460 mm` | **2000s–2010s Desktop & GPU Layer** | `4×` LGA775 / 1155 / AM3 CPUs + `4×` upright `AGP / PCIe 1.0–3.0` GPUs stripped to bare copper fins. | High heat (`~1,400W`); `95 °C` TjMax silicon handles `28 °C–32 °C` mid-stack vortex flow effortlessly. |
| **Deck 4** | `+575 mm` | **2020s Heavy Compute Layer** | `4×` modern multi-core desktop/workstation CPUs + `4×` upright `PCIe Gen 4/5` GPUs on the inner/middle spiral mesh. | Peak heat generation (`~2,200W+`); sits directly beneath the top vacuum hood so intense thermal plumes exit immediately (`< 150 mm` travel). |
| **Deck 5** | `+690 mm` | **2030s–2060s Horizon Reserve** | Pre-wired Aero-Mesh deck with capped `48V` bus tabs, blank optical ferrule ports, and open M3 mounting grid. | Acts as an open aerodynamic stabilizing plenum beneath the extractor hood while reserving 40 years of future silicon drop-in capacity. |
| **Crown** | `+765 – 880 mm` | **Vacuum Extractor & Solid-State TEG Hood** | `9×` (`3×3` array) `140 mm × 38 mm` high-static-pressure industrial blowers (`-38 Pa` to `-52 Pa` negative pressure) + `16×` `Bi₂Te₃` thermoelectric generator modules. | Pulls the entire column upward; exhaust air heats the room directly in winter while the `16×` TEG ring harvests `75W–130W` DC back into the Orchestrator & `SPY` control loop. |

---

## 4. The Coupled 32-Bay Mobile & Tablet Side-Tower ("ARM/NPU Monolith")
Bolted directly onto the East or West corner bus pillars of the main tower (`880 mm` height × `254 mm` width × `508 mm` depth), the Side-Tower houses **32 hot-swappable mobile compute blades** (`8` vertical tiers × `4` bays per tier):
* **Lower 4 Tiers (`16` Bays):** Salvaged `7"` to `13"` tablets (iPads, Surface, Android slates).
* **Upper 4 Tiers (`16` Bays):** Stripped flagship & mid-range smartphones.
* **Linked Mini-Vortex Chimney:** Uses matching `22°` tangential base louvers, perforated G10/aluminum sleds, and `2× 140 mm × 38 mm` top vacuum blowers phase-locked to the main tower's `SPY` bus.

### 4.1 Heavy-Duty Sled & Battery-Bypass BMS Engineering
Modern smartphone PMICs refuse to boot on USB power alone if the battery thermistor (`NTC`) and fuel-gauge ID (`I2C / 1-Wire`) lines are missing, and transient CPU boosts brown out weak supplies. Each sled solves this permanently:

1. **Harvested OEM BMS Protection Strip:**
   * After safely removing and disposing of the lithium-ion pouch cell, the tiny `2 mm × 15 mm` OEM BMS protection PCB is clipped from the battery tabs (`B-` first, then `B+`).
   * `18 AWG` silicone leads from a dedicated **`4.15V` (`8A` peak transient-rated) solid-capacitor buck converter** solder directly to `B+` and `B-` on the BMS strip, which then snaps onto the phone motherboard's native battery connector. The PMIC reads a healthy, 100%-charged factory battery indefinitely with zero fire risk.
2. **DIP-Selectable Thermistor Spoofing (`NTC`):**
   * For boards with discrete battery thermistors, an onboard DIP resistor bank (`10 kΩ`, `47 kΩ`, `100 kΩ` to `GND`) locks the reported battery temperature at `25.0 °C`.
3. **Hardwired `PWR_KEY` Optocoupler:**
   * Solid-state optocouplers soldered across the motherboard's physical `PWR_KEY` and `VOL_DOWN` test pads allow the `SPY` supervisor to hard-reboot or force `Fastboot / EDL / BROM` recovery mode remotely over the bus.
4. **Blind-Mate Industrial Backplane Dock:**
   * Sliding a sled home engages a **12-pin gold-plated heavy-duty blade/DIN connector** carrying `48V_BULK`, `GND`, `10 Gbps` USB3/PCIe differential pairs, and `SPY` (`I3C/CAN`) control lines.

---

## 5. Headless Firmware & OS Bring-Up (Per-Model Strategy)
Keeping the stripped factory phone/laptop motherboard intact preserves `0.35 mm` Package-on-Package (`PoP`) LPDDR routing and multi-rail PMIC power sequencing while stripping away all consumer UI bloat:

1. **Path A — Mainline Linux Headless (`postmarketOS` Console / Alpine Edge):**
   * Used for supported Qualcomm Snapdragon, Exynos, and MediaTek SoCs.
   * Built with `postmarketos-ui-console` (no X11, Wayland, or SurfaceFlinger), freeing `~350–400 MB` RAM and eliminating compositor overhead.
   * Enables `sshd`, USB gadget Ethernet (`g_ether` / NCM), and direct `/dev/dri` OpenCL/Vulkan GPU compute (`Freedreno/Turnip` or `Panfrost`).
2. **Path B — Gutted Headless AOSP (Custom Boot/System Image):**
   * Used for newer or locked-down vendor kernels.
   * Disables `surfaceflinger`, `bootanimation`, `zygote`, `telephony`, `bluetooth`, and `nfc` in `init.<board>.rc`, launching a static-compiled C/C++/Rust compute daemon directly from `init`.
   * Patches `thermal-engine.conf` and `power_supply` sysfs nodes so the SoC never throttles due to missing battery sensors.
3. **Auto-Boot on DC Power Application:**
   * Sets `fastboot oem off-mode-charge 0` (Qualcomm/OnePlus/Motorola) or patches `ro.bootmode` / `lpm.rc` (Samsung/MediaTek) so every node boots directly into its headless OS within 20 seconds of `48V` rail energization without manual button presses.

---

## 6. Cost Engineering: Turnkey Prototype vs. DIY / Salvage Lab Build (CAD, Montreal)

| Subsystem | Turnkey Fab Prototype (1× Full Tower) | DIY / Salvage Lab Optimization | DIY Landed Cost (CAD) |
| :--- | :--- | :--- | :--- |
| **1. Porous Decks (`6× 20"×20"`)** | **$1,890 CAD** *(6× custom 8-layer FR408HR PCBs)* | Raw `2.4 mm` G10/FR-4 sheets drilled/routed on bench + `6×` identical `3"×6"` custom 4-layer `SPY`/VRM spine PCBs (`$35` total). | **$240 – $320 CAD** |
| **2. Heatsinks (`12–16` Units)** | **$2,580 CAD** *(incl. $1,800 custom stamping die)* | Surplus 1U/2U server skived copper heatsinks + retail Thermalright Peerless Assassin 120 SE towers with bent aluminum retention bars. | **$320 – $480 CAD** |
| **3. High-Speed Interconnects** | **$1,750 CAD** *(custom blind-mate mezzanine + SMT)* | Standard `M.2 / Mini-PCIe` breakout cards, shielded PCIe risers, powered USB3 hubs, and an off-the-shelf multi-gigabit/PCIe switch on Deck 0. | **$280 – $390 CAD** |
| **4. Frame, Bus Pillars & `48V` PSU** | **$1,520 CAD** *(custom CNC pillars + new 2400W PSU)* | `2020` T-slot aluminum extrusion + `1/4" × 1/2"` solid copper bus bars + two used `1200W` HP/Dell server PSUs wired in series (`48V` DC) + `$6` buck modules. | **$240 – $330 CAD** |
| **5. Enclosure & Intake Skirt** | *(included above)* | `3.0 mm` clear polycarbonate sheets slotted into T-slot channels + bent aluminum / 3D-printed `22°` tangential intake louvers. | **$130 – $180 CAD** |
| **6. Vortex Fan Array (`33` Fans)** | **$790 CAD** *(new industrial Delta/Sanyo blowers)* | Surplus server chassis high-static-pressure `140 mm` blowers + bulk `70 mm × 15 mm` PWM slim fans. | **$210 – $290 CAD** |
| **7. Top TEG Energy Harvester** | **$340 CAD** *(custom copper ring + 16× TEGs)* | Direct winter room heating (`$0`) + `4×` `SP1848-27145` TEG modules on a small copper collector plate to validate self-powered telemetry first. | **$35 – $60 CAD** |
| **TOTAL ESTIMATED COST (CAD)** | **~$10,010 CAD** *(~$6,300/tower in batch of 3)* | **Complete Working 6-Tier Prototype Built on Bench** | **~$1,455 – $2,050 CAD** |

---

## 7. Phased Execution & Sponsorship Roadmap
1. **Sponsor Pitch Package (PCBWay / JLCPCB / Noctua / Thermalright):** Use the `508 mm × 508 mm` logarithmic-spiral Coanda Aero-Mesh render (`4` inner CPUs + `4` upright era-matched GPUs + `4` canted recessed booster fans) to secure sponsored fabrication of the initial 4-layer/6-layer Aero-Mesh reference decks.
2. **Stage 1 Bench Bring-Up (`~$320 CAD`):** Assemble the `2020` T-slot aluminum pillar frame, solid copper `48V` rails, dual-server PSU supply, polycarbonate draft walls, tangential intake skirt, and `3×3` top vacuum extractor hood to verify negative static pressure across the empty chimney.
3. **Stage 2 Core & Legacy Bring-Up (`~$260 CAD`):** Populate **Deck 0 (Orchestrator & Storage Vault)**, **Deck 1 (80s–90s Legacy)**, and **Deck 2 (The Laptop Layer — Vostro 3550 + initial stripped phones)** to validate cross-decade packet routing and headless auto-boot.
4. **Stage 3 Heavy Compute & Side-Tower Expansion:** Add **Deck 3 (2000s–2010s)**, **Deck 4 (2020s Multi-GPU)**, **Deck 5 (Horizon Reserve)**, and dock the **32-Bay Mobile/Tablet Side-Tower** onto the East/West bus pillars.