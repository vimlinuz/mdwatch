# Markdown showcase

Switch between light and dark mode, then narrow the window. To try live reload, edit this sentence and save the file.

## Typography and links

The first train leaves at **06:40**. Bring a _warm jacket_, ~~a paper ticket~~ **your phone**, and a copy of `route.md`. Read the [Markdown guide](https://www.markdownguide.org/) or jump to the field note.[^route]

A longer paragraph helps reveal how the page feels when you settle in to read. Look at the length of each line, the space between lines, and the contrast between ordinary prose and **emphasized words**. Try zooming in to see how the text wraps.

### Third-level heading

#### Fourth-level heading

##### Fifth-level heading

###### Sixth-level heading

---

## Lists and tasks

- [x] Download the route
- [x] Check the weather
- [ ] Pack the day bag
  - Water and snacks
  - First aid kit
    - Bandages
    - Sunscreen
- [ ] Charge the camera

1. Take the train to the trailhead.
2. Follow the river upstream.
   1. Cross the wooden bridge.
   2. Turn left at the sign.
3. Return before sunset.

## Quotes and alerts

> The path looks different on the way back.
>
> > Stop occasionally and look behind you.

> [!NOTE]
> The trail starts behind the station.

> [!TIP]
> Press <kbd>Ctrl</kbd> + <kbd>S</kbd> to refresh this preview after an edit.

> [!IMPORTANT]
> Carry **enough water** for the entire route.

> [!WARNING]
> The rocks can be slippery after rain.

> [!CAUTION]
> Do not cross the river during a flood.

## Tables

The first column aligns left, the second centers, and the last aligns right.

| Stop            | Status | Distance |
| :-------------- | :----: | -------: |
| Station         |  Open  |   0.0 km |
| Bridge          |  Open  |   2.4 km |
| Hilltop lookout | Closed |  11.8 km |

### Wide table

On a phone, scroll sideways inside the table.

| Station identifier          | Monday | Tuesday | Wednesday | Thursday | Friday | Saturday | Sunday |
| --------------------------- | ------ | ------- | --------- | -------- | ------ | -------- | ------ |
| NORTH_RIDGE_OBSERVATORY_001 | 06:10  | 06:15   | 06:20     | 06:25    | 06:30  | 07:05    | 07:10  |
| SOUTH_VALLEY_BASE_CAMP_002  | 08:10  | 08:15   | 08:20     | 08:25    | 08:30  | 09:05    | 09:10  |

## Code and long lines

Inline code such as `Option<Result<String, Error>>` should sit comfortably beside prose.

```rust
fn main() {
    let stops = ["Station", "Bridge", "Lookout"];
    for (index, stop) in stops.iter().enumerate() {
        println!("{}. {stop}", index + 1);
    }
}
```

```javascript
const distance = 11.8;
const summary = (km) => `The lookout is ${km} km away.`;
console.log(summary(distance));
```

```text
This deliberately long line of plain text should scroll inside the code block without forcing the rest of the document to extend beyond the edge of the screen.
```

<https://example.org/routes/a-very-long-link/thisisonecontinuousstringdesignedtochecklinebreakingonverynarrowscreenswithoutanyspacesorhyphens>

## Mathematics

Inline math like $a^2 + b^2 = c^2$ should align with this sentence.

$$
\int_0^1 x^2\,dx = \frac{1}{3}
$$

$$
\begin{pmatrix}a & b \\ c & d\end{pmatrix}
\begin{pmatrix}x \\ y\end{pmatrix}
= \begin{pmatrix}ax+by \\ cx+dy\end{pmatrix}
$$

## Diagrams

Switch themes while viewing these diagrams.

```mermaid
flowchart TD
    A[Station] --> B{Trail open?}
    B -->|Yes| C[Hilltop lookout]
    B -->|No| D[River walk]
    C --> E[Return to station]
    D --> E
```

```mermaid
sequenceDiagram
    participant Editor
    participant mdwatch
    participant Browser
    Editor->>mdwatch: Save Markdown
    mdwatch->>Browser: Send updated HTML
    Browser->>Browser: Render math and diagrams
```

## Expandable content

<details>
<summary>Open the packing list</summary>

- A folded map
- A flashlight
- A spare battery

</details>

## Footnotes

The distance is measured from the station.[^route] The timetable is illustrative.[^2]

[^route]: The return journey follows the same path.

[^2]: These times are sample data for checking table alignment.
