# KaiserClimb: Die Kaiserpfalz Kaiserslautern
## 2D Cooperative Multiplayer Climbing Adventure (1–4 Players)

**KaiserClimb** is a cooperative 2D multiplayer platform climbing game inspired by the historical **Kaiserpfalz (Imperial Palace)** in Kaiserslautern, Germany.

Built in **Rust** using **Macroquad** for 2D rendering and physics, and WebSocket networking with an authoritative relay model allowing up to 4 players to control characters via their smartphones or PC keyboard.

---

## 🏰 Game Concept & Historical Sections

The game is structured as one continuous vertical climbing journey across three historical sections of the Kaiserpfalz:

1. **Section 1: The Palace Grounds (Die Palastanlage)**
   - **Environment**: Red sandstone boundary walls, medieval courtyard, Kaiserwoog fishpond, and wooden scaffolding.
   - **Historical Learning**: Chronicler Rahewin described the Kaiserpfalz as having a strong surrounding wall, a large fishpond, and an adjacent deer park. Players learn why medieval emperors travelled continuously across itinerant palaces (Reisekönigtum).
   - **Cooperative Challenge**: Collect and position 3 historical markers (Fortified Wall, Fishpond, Wildlife Park), use the rope anchor to assist teammates, and operate dual levers simultaneously to open the portcullis gate.

2. **Section 2: The Domus (Der Große Domus)**
   - **Environment**: The imperial residential palace hall, foundation blocks, wooden lifting mechanisms, and elevated sandstone ledges.
   - **Historical Learning**: The Domus was the principal imperial residential building with documented dimensions of approximately **25m length × 19m width × 19m height**.
   - **Cooperative Challenge**: Carry foundation stone blocks, coordinate rope climbing, and operate shared winch levers to breach the upper floor.

3. **Section 3: The Later Palace Chapel (Die Spätere Doppelkapelle)**
   - **Environment**: Romanesque/Gothic red sandstone arches, masonry fragments, and the double chapel layout.
   - **Historical Learning**: The double chapel was constructed in a later building phase under Emperor Frederick II (Barbarossa's grandson) in the 13th century, distinct from Barbarossa's original 12th-century structure.
   - **Cooperative Challenge**: Distinguish building phase fragments, position them in the altar socket, and ring the dual altar bells to reach the summit.

4. **Imperial Summit & Reconstruction Screen**:
   - Visual architectural reconstruction of the entire Kaiserpfalz complex.
   - Educational recap of all completed challenges and historical facts.

---

## 🤝 Cooperative Gameplay Mechanics

- **Rope Assistance**: A player at a rope anchor presses `[Interact]` to lower the rope. Teammates below hold `[Up]` to grab it and climb (`[Up] / [Down]`), and `[Jump]` lets go. A rope cannot be pulled up while a teammate is still on it. In Section 1 the rope-anchor terrace is too high to jump to: one lead climber takes the narrow wooden pegs on the right, then lowers the rope for the team.
- **Shared Mechanisms (Dual Levers)**: Each gate has two levers far apart. Two players stand at Switch A and Switch B and hold `[Interact]` together for 1.2 seconds. Walking away or letting go releases the lever. A closed gate is solid; once open, the team climbs through it.
- **Cooperative Carrying**: Press `[Interact]` next to an object to pick it up, and press it again to put it down (it falls to the ground). Light markers need one carrier. Heavy objects (marked `x2`: the wall stone and the Domus blocks) only move once two players have picked them up; they move at a controlled speed and slow their carriers down.
- **AI Helper Bots (Disconnect Protection)**: If a smartphone disconnects, a 5-second reconnection grace period begins. If connection is lost, an intelligent bot automatically takes over to follow waypoints, activate partner switches, and carry items so the team is never blocked. Control is immediately restored upon reconnection.

---

## 📱 Smartphone Controller Connection

The game connects to the university input relay (`scilab-0098.informatik.uni-kl.de`) using the credentials from `TOKEN.md`:

```powershell
$env:INPUT_MUX_URL = "https://scilab-0098.informatik.uni-kl.de"
$env:INPUT_MUX_TOKEN = "imx_..."
```

1. Launch the game:
   ```sh
   cargo run
   ```
2. The lobby displays **QR codes and URLs** for Player 1, Player 2, Player 3, and Player 4.
3. Players scan their respective QR code with their mobile phone camera (Safari/Chrome).
4. The smartphone displays a responsive touch gamepad:
   - **D-Pad (Left / Right / Up / Down)**: Move horizontally and climb ropes.
   - **[ A ]**: Jump.
   - **[ B ] / [ X ]**: Interact (lower rope / hold lever / carry object).
   - **[ Menu ]**: Start game from lobby / return.

---

## ⌨️ Local Keyboard Controls (PC Fallback)

The game is also fully playable without smartphones using local keyboard input:

| Action | Player 1 (Keyboard) | Player 2 (Keyboard) |
| :--- | :--- | :--- |
| **Join the game** | Always active | Press any P2 key |
| **Move Left / Right** | `A` / `D` or `Left` / `Right` Arrows | `J` / `L` |
| **Jump** | `Space`, `W` or `Up Arrow` | `I` |
| **Grab rope / Climb up** | `W` or `Up Arrow` (hold) | `I` (hold) |
| **Climb down** | `S` or `Down Arrow` (hold) | `K` (hold) |
| **Interact (rope / lever / carry)** | `E` (tap for rope and carrying, hold for lever) | `O` |
| **Quiz Answer (Checkpoint)** | `1`, `2`, `3`, `4` or `A`, `B`, `X`, `Y` | Phone buttons |
| **Start / Confirm** | `Enter` or `Space` | `Menu` on controller |

`W` / `Up` (and `I` for P2) grabs a rope when you stand at a lowered one, and jumps everywhere else.

---

## 🧪 Testing

Run the automated test suite verifying physics, collisions, shared mechanism synchronization, rope assistance, and bot takeover:

```sh
cargo test
```
