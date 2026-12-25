# Steerline: user guide

The complete guide to the plugin. The summary and the images are on the [main page](../README.md) ([en español](readme/README.es.md)). This guide is translated from the Spanish original, [guia.md](guia.md); the other documents it links to are in Spanish.

A native Open CAD Studio (OCS) plugin for analyzing the **vehicle turning paths** (the swept path) of buses and trucks. You drive the vehicle with clicks on the plan, see its swept path live and, when you finish, it is left drawn as ordinary OCS entities (polylines on their own layers). The path is saved in the DWG and can be continued, edited, switched to another vehicle or deleted later.

- Plugin id: `cl.steerline`. Ribbon tab: "Steerline".
- Internal units: meters and radians. The drawing is scaled by its unit or by the one chosen with the gear at the end of the ribbon (see [Drawing units](#drawing-units)).
- Steerline speaks the language of OCS: Spanish, English, French, German, Italian, simplified Chinese, Japanese, Korean, Brazilian Portuguese, Polish or Finnish. Any Portuguese, European Portuguese included, shows Brazilian Portuguese; any other language, traditional Chinese included, shows English. In Chinese, Japanese and Korean, what Steerline draws is in English, because drawing fonts may lack their characters: the sheet, the speed profile, the template labels and the vehicle's name in the drawing, except the names you give your own vehicles, which are drawn as you wrote them. A language change reaches Steerline without restarting OCS: since OCS 2026.49 (OCS PR #3852), OCS restarts its plugins with the new language as soon as no plugin command or dialog is open. A new Steerline session then starts: what is remembered during the session, such as the radius of **Steering** or the last values of **Simulate** and **Profile**, goes back to its initial value.
- The dialogs write numbers with the decimal separator of the OCS language: a comma in Spanish, French, German, Italian, Portuguese, Polish and Finnish, and a point in English, Chinese, Japanese and Korean. In Spanish, French, German, Italian, Portuguese, Polish and Finnish they are read with a comma or with a point, as is customary in CAD: "1.500" is 1.5. In the other languages they are read only with a point. A number with more than one separator, such as "1.500,5", is not accepted.
- No vehicle data is invented: every dimension in the library carries its source. The dimensions are taken from published sheets; those derived from them, or assumed because no sheet publishes them (the tire width, for example), are marked as derived or assumed, with their rule, in each vehicle's file (the `derived` field of their source).

## Supported OCS version

**OCS 2026.52** (plugin API 81). The plugin runs in a separate process, and OCS accepts it only if its transport schema matches OCS's own, so **it has to be rebuilt for another OCS version**: the pins of `ocs_plugin_api` and `opencaddocument` in `crates/steerline_plugin/Cargo.toml`, the revision of the drawing-file library that `opencaddocument` pins (and `Cargo.lock` records), and `api_version` and `wire_schema` in `plugin.toml` change together. The compiler is pinned to Rust 1.99.1 (`rust-toolchain.toml`).

## Installation

Steerline needs **OCS 2026.52** (plugin API 81) on Windows, Linux or macOS, on x86_64 or ARM. Every change is tested on Windows, Linux and macOS. Every release builds a library for each system and architecture, and tests each one before publishing it. In OCS itself it has been used on Windows x86_64 and on Linux; macOS has not been tried yet.

1. In OCS, open the plugin manager: **Plugins** on the start page, or the `PLUGINS` command.
2. Under **Add from GitHub**, paste `https://github.com/jespinolao/steerline` and choose **Add repository**.
3. Choose **Install** on Steerline.
4. Restart OCS. Steerline appears as its own ribbon tab.

### Building from source

For development only. Building requires [Rust](https://rustup.rs) (rustup picks the pinned version by itself). From the repository root:

- Windows: `powershell -ExecutionPolicy Bypass -File tools\instalar.ps1`
- Linux and macOS: `sh tools/instalar.sh`

The installer for Linux and macOS was tested on Ubuntu 22.04 and on macOS 15, without OCS: it builds and installs the library under its name and removes an earlier installation.

The installer builds with `cargo build --locked --release -p steerline_plugin --lib` and copies the library and `plugin.toml` to the `cl.steerline` folder inside the OCS plugins folder:

| System | Plugins folder |
|---|---|
| Any, if it is defined | `OCS_PLUGINS_DIR` |
| Windows | `%APPDATA%\OpenCADStudio\plugins` |
| macOS | `~/Library/Application Support/OpenCADStudio/plugins` |
| Linux | `$XDG_CONFIG_HOME/OpenCADStudio/plugins` or `~/.config/OpenCADStudio/plugins` |

The library carries the name it has in the published releases, the one the OCS plugin manager looks for: `cl.steerline-windows-<architecture>.dll`, `cl.steerline-linux-<architecture>.so` or `cl.steerline-macos-<architecture>.dylib`, with `aarch64` or `x86_64` as the architecture. Before copying it, the installer removes the other libraries from the `cl.steerline` folder, because OCS loads the first one it finds: this way, a build of your own replaces a release installed from the plugin manager, and the other way round.

**Restart OCS** after installing. To test without touching your installation, set `OCS_PLUGINS_DIR` to a test folder before running the installer. The first releases were installed in a folder with another name: when it finishes, the installer removes any other plugin folder that holds one of those releases (it recognizes it by its `plugin.toml`), and its library, because with both, OCS would load Steerline twice. It never removes a folder with `Cargo.toml` or `.git`, which is source code. If OCS is open and the folder cannot be removed, the installer says so: close OCS and delete the folder.

When you update from 1.0.3 or an earlier release, the Steerline buttons you added to the OCS Quick Access Toolbar turn grey, because their commands were renamed: remove them and add them again from the ribbon.

## How to use it

1. **Drive** button (`STLN DRIVE`): give the start point (the center of the front axle) and the start direction of the vehicle. Typed: `STLN` and, at the "Action <DRIVE>:" prompt, a click on the start point, or Enter and then the point, clicked or typed (see "Commands").
2. Click each next point. The plugin uses the point that OCS hands it. Each point is solved according to the mode, which the prompt shows (for example "Next point [free mode, minimum radius … m] (Enter ends):"):
   - **Free** (the starting mode): click each point, or drag the cursor along the way and click at the end; the click fixes the segment, and the center of the front axle passes exactly through it. No arc is tighter than the turning radius (the vehicle's minimum, measured at the center of the front axle, or the radius set in **Steering**). There are no transitions and no speed. A click that cannot be reached (inside the turning circle, behind the vehicle or too close) is rejected with the reason, for example "Point inside the turning circle."; the preview marks it in color 1 (red). The preview always shows what the click will give.

     **By clicks.** A click without a drag, or with the cursor carried straight from the previous click (no point of its way strays from the straight line to the click by more than max(0.25 m, L/20) or 2 % of its length, with L the wheelbase), joins the points. At each click the vehicle can **stop and turn the steering wheel** in place, up to full lock, and from there it drives on with the steering wheel held until the next click. With the steering wheel held, the body turns rigidly about a center on the line of the rear axle, and the center of the front axle travels an arc of radius L / sin δ that passes exactly through the point: δ is the only wheel angle that reaches it from where the vehicle was left, tan δ = 2L · sin α / (d + 2L · cos α), with d the distance from the front axle to the point and α its angle to the heading of the body. So the path of the front axle may break at the click, where the wheels turn; the body does not jump. The segment of a click depends only on where and how the vehicle was left at the previous click, not on the next click: a click and Enter give that same segment. Every click that can be reached without going past full lock, or past the angle of the radius set in **Steering**, asin(L / R), is accepted. One that asks for more is rejected ("Point inside the turning circle."), and so is one that the arc would reach only after half a turn or more ("Point behind the vehicle."). There is no limit to changing sides between two clicks: the vehicle stops and turns the steering wheel.

     Example: a cone in the middle of the lane, with the 12.36 m AASHTO intercity bus (minimum radius 11.53 m). From the start point, with direction +X, click to the right of the cone, 12 m ahead and 1.5 m to the right, and back in the lane, 8 m further on. The bus turns its wheels to −4.0° as it sets off and reaches the cone; there it stops, turns them to +11.1° and goes back to the lane. With the tangent arc used before, the click back in the lane fell inside its turning circle. With the cone at 8 m, it turns them to −7.0° and to +11.8°. With the steering wheel held between clicks, each segment is a single arc: with the cone at 20 m, back in the lane at 40 m and a far click at 100 m, the bus passes through the three points and strays up to 1.14 m to the left of the lane before reaching the 100 m. To follow a lane closely, click at shorter intervals or, if its centerline is drawn, use **Follow line** (see "Following a line").

     **The wheels at the click.** The tires that turn do so in place, and what they sweep as they turn counts in the swept path, on the safe side: each one is a rectangle of its diameter (the one in the plan) by its width, which turns about its center with its Ackermann angle. Where a tire sticks out of the body, the swept path widens at the click. The machines with rear-only steering (the forklift, the reach stacker, the combine harvester) turn their rear wheels at a standstill: their front axle, with fixed wheels, is always tangent to the body, so its path does not break and their click is the tangent arc. Their rear wheels go to the angle of the curve that the front axle travels, so, in every mode, they turn in place where the curve changes (from an arc to a straight, for example), and what their tires sweep there also counts. Those with frame articulation (loaders, rollers, articulated dumpers, the motor grader) do not turn at a standstill: turning in place, the frame bends and moves the body, which Steerline does not compute. Their clicks work as before: the tangent arc and, when the next click arrives, the segment solved again to reach the point with the point's tangent (the direction from the previous point to the next one), in an S if needed, with the wheels crossing from one side to the other no faster than the calculation engine's default steering rate (5 km/h with 6 s lock-to-lock).

     **By dragging.** While the cursor moves, Steerline keeps its **trail**: a new point each time the cursor moves at least max(0.25 m, L/20) away from the previous point. The vehicle **follows** that way: at each step, the center of the front axle takes the direction of the trail at ℓ ahead of the trail point closest to it, with ℓ = L / 8 (no less than 1 m), corrects its distance to the trail without overshooting or oscillating, and advances a short arc. The direction of the trail is measured over a stretch of ±ℓ, which smooths out the jitter of the cursor. Where the cursor turns no tighter than the vehicle, the drawn line follows the cursor's way, without cutting its curves; where it turns tighter, the vehicle falls behind and gets back onto its way afterwards. For example, an S of ±1.5 m over 20 m around a cone: the 12 m bus, the Yutong E12 and the 5.79 m REDEVU car pass 1.46 m from the centerline of the lane, curving right, left and right, and reach the click aligned with it; before, the pursuit used then passed at 1.05, 1.23 and 1.44 m. A loop of the cursor inside the turning circle is skipped. If the cursor goes back (it ends up more than 90° from the direction with which the trail arrives over its last L meters, also in a very tight U-turn of the cursor, or after shooting forward), the trail goes back to the last point from which the cursor lies ahead, within 45°, and continues from there. A cursor behind the vehicle does not enter the trail. The first movement of the cursor after the direction click, which falls on that same point, does not enter. So a still or trembling cursor adds no segments. The trail of a click is at most 2 km long and, with the click, at most 2 km of travel: a click that would exceed that is rejected.

     The click adds its point at the end of the trail and fixes the whole segment: the vehicle follows the trail until what is left of it is shorter than ℓ, and from there it takes the arc tangent to its direction up to the click, where it ends exactly. If the click lies less than one step from the last point of the trail, it replaces that point. If the click lies behind the direction with which the trail arrives, the trail goes back to the last point from which the click lies ahead, as with the cursor. If it lies ahead of no point of the trail (to one side of the end and behind it, for example), the drag is not discarded: the vehicle follows the whole trail and heads for the click from the last step from which it can be reached, as explained next. If the click cannot be reached from the end of the trail (it lies inside the turning circle, typically after a corner tighter than the vehicle), the vehicle carries on along the extension of the trail beyond the click, in its last direction, while the click lies ahead, until it reaches it; if that fails too, it heads for the click from the last earlier step from which it can be reached. If it cannot be reached in any of those ways, it is rejected and the trail is kept. The trail never reverses by itself: to back up, use the **Reverse** button (see **Reverse**, below); in reverse, the rear axle pursues the trail as before, aiming at the trail point at the look-ahead distance L ahead of it. The trail is rebuilt only from the last click: changing the mode or the turning radius discards it.

     Example: a bus bay with the Mercedes-Benz O 500 U (minimum radius 9.83 m). From the start point, with direction +X, take the cursor to the back of the bay, 8 m ahead and 2.5 m to the right, and back to the lane up to 16 m ahead, and click there. The bus enters the bay turning at most with its minimum radius, reaches the back and straightens up to the click, where it ends exactly.

     Each click is saved as a single step with its point; a dragged one, also with its **trail** (its points, no less than one step apart and no more than 2 km long), not with the arcs it gave. Each time the path is solved again (when it is drawn, continued, simulated, in its speed profile, after `EDIT` of an earlier point, with `VEHICLE` or, in a path uncoupled by an earlier version, with `COUPLE`, or if the pose it starts with changes), each click is solved from where the vehicle really starts, with its wheelbase and its turning radius; a click of Free by clicks turns the steering wheel at a standstill from the angle with which the vehicle arrives. So moving a click with `EDIT` redoes its segment and the ones that follow; with frame articulation, also the previous one, which arrives with the tangent of its point. A change before a dragged click is not carried along: the vehicle follows the trail again from where it starts and settles onto it. There is one vehicle outline per user click; `EDIT` shows and moves only the clicks (the trail stays where it was), `REMOVE` removes the last click with its trail and `VEHICLE` keeps the clicks and their trails. If, with the new vehicle or after `EDIT`, a dragged click can no longer be reached from the end of the trail (for example, a U-turn of the cursor tighter than the turning radius of the new vehicle), the vehicle heads for it from the last step from which it can be reached, as when driving. A click that can no longer be reached in any way is skipped and marked in red (see `STLN EDIT`, in "Commands"). The steering wheel passes on to the next click as it was left, in any mode (Free, Arc or Straight). The clicks of Free by clicks in paths drawn before Free turned at a standstill are solved with the current rule: they also turn at a standstill. Those drawn with even earlier versions of Steerline are still solved the same way when they are continued or edited: the Free clicks of one arc per click, with their tangent arc; the dragged ones, with the pursuit used then (the center of the front axle aimed at the trail point L ahead of it, and cut the curves on the inside); those that saved each arc of the pursuit as a step with its end point, step by step (after `VEHICLE` or `EDIT`, the point of one of those steps may fall inside the turning circle: it is skipped and, if it was the last one of a user click, the click is shortened and its point is marked in red); and those of the smooth-curve Free, with that curve.
   - **Arc**: an arc of **fixed radius**, whose **angle** is set by the point: the vehicle turns with that radius (the radius set in **Steering** or, without it, the vehicle's minimum) and the arc ends on its circle, on the line from the center of the circle to the point; the angle goes from 1° to 359°, towards the side where the point is. The preview shows the arc while the cursor moves; the prompt shows the radius and, after each click, the angle of the drawn arc ("radius 12.46 m; last arc: 90°"). OCS updates a plugin's prompt only on a click, not when the cursor moves. If the point lies less than 1° from the current direction, the segment is **straight**. It serves to reproduce the figures of the standards (AASHTO, REDEVU).
   - **Straight**: the point is projected onto the current direction and the segment is always **straight**, up to that projection. A point whose projection falls behind the vehicle is rejected.

   The **Free**, **Straight** and **Arc** buttons on the ribbon (`STLN FREE`, `STLN STRAIGHT` and `STLN ARC`) change the mode while driving. OCS does not let you type options to a plugin command while it asks for a point (what you type is taken as an invalid point), so the change is made with those buttons: OCS leaves the drive to handle the button, and Steerline resumes it where it was, with the same points, in the new mode. Each `STLN DRIVE` and each `STLN CONTINUE` start in free mode. If you cancelled a drive with Escape, the buttons also resume it, unless in the meantime you have used another command that writes to the drawing or changes the vehicle: `STLN DRIVE`, `STLN FOLLOW`, `STLN CONTINUE`, `STLN BRANCH`, `STLN COPY`, `EDIT`, `REMOVE`, `VEHICLE`, `UNCOUPLE`, `COUPLE`, `DELETE`, `SHEET`, `SIMULATE`, `PROFILE`, `CLEARANCE`, `TEMPLATE`, `CORNER`, `3D`, `LIBRARY <id>` (also when choosing a vehicle in the library dialog), `CUSTOM`, or `SETTINGS` or `STYLE` accepted with some change (`REVERSE`, `STEERING`, `COMMANDS`, and `SETTINGS` or `STYLE` cancelled or accepted without changes, do not discard it), or unless the tab holds another drawing (OCS opens a file in the active tab if it is empty and unsaved) or the drawing has changed its name or its units; in those cases the drive is discarded without drawing anything.

   **Reverse**: the **Reverse** button (`STLN REVERSE`), under **Arc** on the ribbon, switches the direction of travel while driving, with the same mechanism as the mode buttons: OCS leaves the drive and Steerline resumes it where it was, now in reverse (or, when you press it again, forward), in the same mode. While reverse is in effect, the prompt says so: "Next point of the rear axle, in reverse [free mode, minimum rear axle radius … m] (Enter ends):". Each `STLN DRIVE` and each `STLN CONTINUE` start forward. This way, forward and reverse clicks mix in one path, to park or to maneuver.

   In reverse, the point that goes to each click is the **center of the rear axle** of the first unit, not that of the front axle: a reversing vehicle is stable if it is steered by its rear axle. The click is solved as in the current mode, seen from the rear axle and in its direction of travel: Free (by dragging: the rear axle pursues the trail of the cursor, aiming at the trail point at the look-ahead distance L ahead of it), fixed-radius Arc or Straight. The rear axle never turns tighter than its minimum radius, R<sub>t</sub> = L / tan δ<sub>max</sub>, with L the wheelbase and δ<sub>max</sub> the maximum wheel angle; with a radius set in **Steering** (which is that of the front axle, R), the rear axle's is √(R² − L²). The front axle goes rigidly ahead of the rear one, at the distance L, and the body faces against the direction of travel, tangent to the path of the rear axle. A point ahead of the rear axle, more than 90° off its direction of travel or inside its turning circle is rejected with the reason ("Point ahead of the rear axle." or "Point inside the turning circle of the rear axle."). When the direction of travel changes, the vehicle stops: the wheels can turn in place, and the next segment starts from where it was left. In reverse, with front-only steering, each click goes with the fixed steering of its curve, so it also turns in place when setting off from each click; the other vehicles (counter-phase, skid steering, rear-only steering or articulated) steer while reversing, without stopping. Where the wheels turn in place (when the direction of travel changes, at each Free click and, with front-only steering, at each reverse click), what their tires sweep as they turn counts in the swept path, on the safe side.

   The towed units (semitrailers, the rear body of an articulated bus) follow with the same tractrix as forward, but pushed, and that is unstable: a small deviation grows by itself and the trailer jackknifes. Steerline does not correct it: the articulation grows as in reality, and the outlines in red show where. To reverse with a trailer, do it in short segments and straighten forward.

   The drawn route is that of the guide point: one polyline for each stretch in one direction of travel, cut at each cusp (where the direction of travel changes); forward, that of the center of the front axle, and in reverse, that of the center of the rear axle, which passes through the clicks. The route of the front axle in reverse shows in the tracks of its wheels. The arrows go on those polylines and point in the direction of travel; the preview traces the same. There is an outline at each cusp, and the swept path covers both directions. `EDIT`, `REMOVE`, `VEHICLE` and `CONTINUE` work with reverse clicks; `CONTINUE` always goes on forward, from where the vehicle was left. The paths drawn before reverse existed all go forward. `STLN SIMULATE` does not simulate reverse yet (see "Simulate").

   **Steering** (advanced setting): the `STLN STEERING` command opens a dialog with a single value, the **turning radius** (m): the radius with which the Arc clicks turn and the tightest of the Free clicks, which do not turn the steering wheel at a standstill beyond its angle, asin(L / R); no smaller than the vehicle's minimum; equal to the minimum, it is the vehicle's minimum (a smaller radius is not accepted). The value applies to the following clicks, and each click keeps its own. Without a drive in progress, it applies to the next drive of the session. The speed, the lock-to-lock time, the superelevation and the side friction no longer govern the Free mode.

   The speed does not govern the Free mode. It governs the simulation of `STLN SIMULATE` (see "Simulate") and the Free clicks with speed of earlier drawings, which keep their speed. In those, the tightest turning radius of each click is the largest of three: the vehicle's minimum, the set radius and the minimum radius for the speed,

   R<sub>v</sub> = v² / (127 · (e + f)),

   with v in km/h, e the superelevation and f the side friction, both as fractions. By default, e = 0 % and f "from the table": the **Side friction** field left empty takes the maximum side friction of the table of the drawing's standard (see "Side friction standard") at the given speed, with linear interpolation between its values. Beside it, a note gives the value, the standard and the speed of the table, for example "0.17 (MOP, 60 km/h)". Below the first speed of the table, its first value is used, and the note says "from" that speed ("0.31 (MOP, from 25 km/h)"); above the last one, its last value. The superelevation goes from −10 to 10 % (a negative value is adverse superelevation) and the set friction, from 0.05 to 0.5. The dialog rejects a sum e + f of zero or less. With the default values, at 5 km/h the vehicle's minimum governs, as before. Arc and Free do not use the speed: their radius is the set one or, if there is none, the vehicle's minimum. The tables and their sources are in [docs/fuentes-friccion-lateral.md](fuentes-friccion-lateral.md).

   While the steering wheel turns, the center of the front axle may describe, over a short stretch, a curve tighter than the minimum radius, as in reality.
3. The preview follows the cursor (in straight mode, its projection). A click that cannot be driven (a repeated point or one too close, or one behind the vehicle in free mode; the straight mode does not reject it, because it projects the point) is ignored, and the prompt says why. A click whose segment would exceed 2 km of travel is also rejected: it is a stray click, not a segment.
4. **Ctrl+Z** undoes the last click of the drive in progress: everything goes back to how it was before that click, including the previous click if the last one had solved it again, and a dragged click goes with its trail. With no new clicks, it undoes the direction click and then the start point; when continuing a path (`CONTINUE`, `BRANCH` or `COPY`), it asks for the path again. With nothing to undo, Ctrl+Z does what it always does in OCS. Outside a drive, Ctrl+Z is the OCS undo.
5. **Enter** finishes and draws; **Escape** cancels without drawing anything. Each drawn path is undone with a single `UNDO`; the same goes for `BRANCH`, `COPY`, `EDIT`, `REMOVE`, `VEHICLE`, `UNCOUPLE`, `COUPLE`, `SHEET`, `TEMPLATE`, `CORNER`, `SIMULATE`, `PROFILE`, `CLEARANCE`, `STYLE`, `3D` and `DELETE`.

### Outlines and warnings

The vehicle is drawn with **one outline per user click** (not per trail point of Free), plus the poses with a warning, which go in **red**: those beyond the articulation limit and those in which the vehicle jackknifes. `STLN STYLE` can add an outline every so many meters (see "Style"), and the path of a followed line carries its own (see "Following a line"). **Clearance** adds one where the vehicle passes closest to a curb and another where it passes closest to an obstacle (see "Collisions and clearance"). The preview draws the outline at the start point, at each click already given and at the end of the segment towards the cursor, with the front axle, the swept path and, in magenta (color 6), the stretches beyond the articulation limit or in which the vehicle jackknifes. The arc limited to the minimum radius and the line to a point that cannot be reached go in red (color 1).

### Simulate

The **Simulate** button (`STLN SIMULATE`) drives a drawn path again with speed, steering wheel, superelevation and friction, and draws the simulation on top. First it asks for the path to simulate ("Select the path:"); if a path is selected when you press it, it takes that one without asking. Templates are not simulated: choosing one gives the error "Templates are not simulated." and the entity is asked for again. Neither is a path with reverse clicks: "Reverse driving is not simulated.", and the entity is asked for again. Then it opens the **Simulate** dialog of that path, with four values and an advanced tolerance: **speed** (km/h), **steering lock-to-lock time** (s), **superelevation** (%) and **side friction** (empty: the table's). While the friction is empty, the table's value at the typed speed shows beside it, for example "0.28 (MOP, 30 km/h)", and it changes when you type another speed. The dialog brings the last values accepted in the session or, the first time, 5 km/h, the standard's 6 s, 0 % and the table's friction. The limits are the usual ones: speed and time greater than 0, superelevation from −10 to 10 %, friction from 0.05 to 0.5 and e + f greater than 0. A value outside them opens the dialog again with what was typed and the reason ("Not simulated: …"). When you accept it, the path is simulated. Escape, when the path is asked for or in the dialog, cancels without drawing anything.

The **Simulate** dialog also has an option, which is saved with the simulation (drawings saved earlier open with the default values):

- **Reach tolerance (m)**: an advanced option (0.05 by default, from 0.01 to 1). It is how far the simulated end of a click may lie from the drawn end and still count as reached. Out of range, the dialog opens again with the reason. A larger tolerance lets larger deviations through without cutting the simulation at that click.

**Lock-to-lock time.** To the right of its box is the **Source** list:

- **Standard: 6 s**, the default option. It is the time that Austroads, *Design Vehicles and Turning Path Templates Guide*, AP-G34-23 (2023), §3.5, sets for all vehicles, with the turns drawn at 5 km/h (§3.1). Denmark's guide to the turning curves (Vejregler, 2020) recommends the same.
- **Vehicle**, with the published time of the vehicle being simulated, for example "Vehicle: 4.8 s" on the Cat 745. It is the time its manufacturer publishes. On the design trucks and buses of Sweden's VGU, it is the one the standard itself gives: 7.4 s on the rigid ones and 7 s on the articulated ones; on the Danish design vehicles, too, the 6 s of their guide. On Ontario's double, the 6 s of its ministry's guide on long combination vehicles. On those of Iceland, the 6 s of theirs. On those of Ireland, it is the one printed on the sheet of each vehicle: 3 s on the tractor-semitrailer and the truck with trailer, 4 s on the car and the bus, and 6 s on the truck and the articulated bus. On those of California, it is the 6 s printed on the sheet of each vehicle. If there is neither, it is the time of its class in the Auckland Transport turning templates (2024), only if the vehicle fits that class as the templates define it, by its type and by its length: 4 s for cars with no trailer up to 5.06 m and vans with no trailer up to 6.36 m; 6 s for rigid trucks from 8.3 to 12.6 m, trucks with a trailer from 22.24 to 23.15 m, tractor-semitrailers from 17.9 to 19.38 m (a tractor alone has none), double semitrailers up to 22.35 m, rigid buses from 11.3 to 14.5 m, articulated buses up to 19 m and fire trucks from 9.05 to 10.7 m. Each type uses only the lengths of its own templates. The other design vehicles of the standards, and the VGU's cars and farm tractor, take the standard, Austroads' 6 s: the others give no time for them. A custom vehicle inherits the manufacturer's, the DN-GEO-03060's, the VGU's, the Vejregler's, the Icelandic guide's, the HDM's, the Ontario guide's or the standard's time of the library vehicle it comes from, even if it is a copy of another copy; a class time is judged by its own type and length. The others (the mining trucks, the machines without their manufacturer's figure, the motorcycles, the bicycle, the tricycle and those that do not fit their class, such as the F-150, the Hino tractor alone, the Yutong E9 or the 15 m Marcopolo bus) have no published time, and their list does not offer this option. Each value, with its source, is in [Lock-to-lock time](fuentes-tope-a-tope.md).
- **Other**, the one you type.

Choosing **Standard** or **Vehicle** writes its time in the box, and typing in the box chooses **Other**. The list opens on the option accepted last in the session: with **Vehicle**, the time of the new vehicle or, if it has no published one, **Standard**; with **Other**, the accepted time.

Simulate does not stop to turn the steering wheel: it turns it while moving, at the given speed and with the lock-to-lock time. Where Free turns the steering wheel at a standstill at a click, Simulate shows whether at that speed there is time to turn it: if not, the steering wheel is limited from the click on and the next click may not be reached. For a maneuver at walking pace, lower the speed.

The simulation follows the steering that the drawn path of the center of the front axle asks for, with two limits: the steering wheel does not turn faster than the lock-to-lock time allows at that speed, nor tighter than the minimum radius for the speed, R<sub>v</sub> = v² / (127 · (e + f)) (or the vehicle's full lock). With no limit acting, what is simulated is what is drawn. There is no driver who corrects: after a limit, the vehicle carries on with the drawn steering and strays. A click whose simulated end lies farther than the **reach tolerance** (5 cm by default) from the drawn one is not reached: the simulation is cut there, draws a line to the click and sets off again from the drawn path at that click, with the vehicle as the drawing leaves it at that point (its units and its steering, without going past the limit for the speed). All the clicks, Free, Arc or Straight, are driven with the same limits: the instantaneous steering of the standards' templates is a drawing convention, and the simulation checks what a real driver can do. The Free clicks with speed of earlier drawings are driven with the settings of the dialog, not with their saved speed.

What is drawn goes on the `STEERLINE-SIMULACION` layer (color 4), on top of the path, which does not change: for each simulated stretch, the route of the front axle, the swept path, the wheel tracks and one outline per click (on a followed line, also its own). In red (color 1) go the poses beyond the articulation limit or in which the vehicle jackknifes, the stretches of the route in which the steering wheel cannot turn as far as the drawing asks, and the lines to the clicks that are not reached. The deviation is the largest distance from the simulated front axle to the drawn polyline, sampled every 5 cm.

The simulation is saved with the path (its settings), so it is redone the same way when the drawing is reopened, and the sheet shows its values. Simulating again replaces it, and each simulation is undone with a single `UNDO`. `EDIT`, `VEHICLE`, `UNCOUPLE`, `COUPLE`, `REMOVE` and `CONTINUE` delete it; `DELETE` removes it together with the path; `SHEET` and `CLEARANCE` keep it.

### Speed profile

The **Profile** button (`STLN PROFILE`) computes the operating speed along a drawn path and shows it on the plan. It is a design check that complements **Simulate**: it says at what speed what is drawn can be driven; it does not change the path.

The profile is the forward operating speed: a path with reverse clicks has none. Choosing one gives the error "There is no speed profile with reverse driving." and the entity is asked for again. If a path with a profile gains reverse stretches (for example, when it is continued with **Reverse**), the profile is removed when the path is redrawn.

First it opens the **Speed profile** dialog with seven values: **maximum speed** (km/h), **starting speed** (km/h, from 0 to the maximum), **acceleration** and **deceleration** (m/s², greater than 0), **superelevation** (%, from −10 to 10), **side friction** (empty: the table's; set, from 0.05 to 0.5) and **marks every** (m, 1 or more). With the friction empty, the table's value at the maximum speed shows beside it, as in **Simulate**; in the curves, where the speed drops, the table gives a higher friction. The dialog brings the last values accepted in the session or, the first time, 50 km/h as the maximum and starting speed, 0.47 m/s² of acceleration, 1.40 m/s² of deceleration, 0 % superelevation, the table's friction and marks every 10 m. A value out of range opens the dialog again with what was typed and the reason ("Not drawn: …"). Then it asks for an entity of the path and, finally, for the point where the graph goes (the origin of its axes). Escape cancels without drawing anything.

At every 0.5 m of the route of the center of the front axle, the speed does not exceed three limits:

- the maximum speed;
- that of the curve, v = √(127 · R · (e + f)) km/h, with R the radius of the route of the center of the front axle (m), e the superelevation and f the side friction, both as fractions: it is the minimum radius for the speed, R = v² / (127 · (e + f)), solved for v. A straight does not limit. Where a Free click turns the steering wheel in place, the speed does not exceed the highest at which **Simulate** reaches that click: with the lock-to-lock time of the path's simulation (without one, the standard's, 6 s) and its reach tolerance. A small turn is made on the move, without lowering the speed, and one almost at full lock, almost at a standstill. With the table's friction (that of the drawing's standard, as in "Simulate"), f depends on the speed, and the speed is the one that satisfies v = √(127 · R · (e + f(v))). On a stretch in which the steering wheel turns (the Free clicks with speed of earlier drawings, for example), the radius is that of the turn of the body, L / |sin δ|: the side friction balances the centripetal acceleration of the vehicle, which turns with its body. On a steady arc it is the radius of the center of the front axle, so the transition joins the arc without a jump. The radius of each sample is the smallest between the previous sample and the next one, so the speed never exceeds the limit of the curve between two samples;
- the acceleration and the deceleration: starting from the starting speed, the vehicle accelerates with the given acceleration and brakes before each curve with the given deceleration, so as to enter it already at its speed.

What is drawn goes on the `STEERLINE-VELOCIDAD` layer (color 2):

- a mark perpendicular to the route every "marks every" meters, from the start, with the speed at that point ("35 km/h"), readable the right way up;
- the graph of the speed (km/h) against the distance (m), 40 × 16 m of the drawing, with its axes, ticks and numbers, the speed line and the title "Speed profile – {vehicle}";
- below the graph, a table: the maximum and minimum speed of the profile, acceleration, deceleration, superelevation and friction.

The speeds are labeled in whole km/h, rounded down: what is labeled never exceeds what is computed.

Requesting it on a turn template (`STLN TEMPLATE`) also works: the template stays a template. The profile is saved with the path (its settings, the mark spacing and the point of the graph, in meters), so it is redone with the new route when the drawing is reopened and with `EDIT`, `REMOVE`, `CONTINUE`, `VEHICLE`, `UNCOUPLE`, `COUPLE`, `SHEET`, `SIMULATE`, `CLEARANCE` and `STYLE`; `DELETE` removes it together with the path. Requesting it again replaces it: a path has a single profile. If, when the path is redone, the profile can no longer be computed, the path is drawn anyway, without it. Each profile is undone with a single `UNDO`. Drawings saved earlier have no profile and open the same as before.

### Collisions and clearance

The **Clearance** button (`STLN CLEARANCE`), next to **Profile**, checks whether the vehicle of a path fits in the space there is. It marks the curbs that the wheels run over and the obstacles that the body touches, marks where the vehicle passes closer than the clearance you ask for, and writes the smallest distance. It does not change the path.

First it asks for the path ("Select the path:"); if one is selected when you press the button, it takes that one without asking. Then it opens the **Collisions and clearance** dialog:

- **Curbs (wheels)**: the layers with what the wheels must not run over. They are compared with each tire, on its own axle and turned as it is at each moment.
- **Walls and obstacles (body)**: the layers with what the vehicle must not touch, such as walls, posts, cones or parked cars. They are compared with the body and with the tires that stick out of it.
- **Select in the drawing**, below each list: closes the dialog, asks for an object ("Select a curb:" or "Select an obstacle:") and comes back to the dialog with the layer of that object selected. It also works for what is inside a block or an external reference. Enter goes back to the dialog without selecting anything. An object on a layer without lines, such as one that only has texts, gives the error "Layer TEXT has no visible lines." and the command asks again.
- **Clearance to curbs (m)** and **Clearance to obstacles (m)**: the distance asked for to each, from 0 to 10 m. The first time they are 0 m and 0.30 m. With 0 m, only what is touched is marked.
- **Draw the clearance**: also draws a dashed line around the swept path and the wheels that stick out of it, at the distance in **Clearance to obstacles (m)**. With 0 m it is not drawn, because it would lie on top of the swept path.

You select layers, not objects: everything on the layer counts, including a lowered curb that the vehicle crosses on purpose. The lists show the layers that have some visible line, with the selected ones at the top. If the body must not pass over the curb either, select its layer in both lists.

**What each mark means.**

| Mark | Meaning |
|---|---|
| Red band, 0.15 m wide | The part of the line that the vehicle touches. If a wheel climbs a curb, everything between where it goes up and where it comes down, and if it goes over an island that stays whole under the vehicle, its entire edge. |
| Orange band, 0.08 m wide | The part that is closer than the clearance. |
| Red or orange circle | The same, around a post or a piece smaller than the band. |
| Line with a number, for example "0.33 m" | The smallest distance, between the two nearest points: one for the curbs and another for the obstacles. Green if it meets the clearance, orange if it is smaller and red if the vehicle touches. |

By default, the outline of the body is red too. To tell the marks apart better, give it another color in **Style** (`STLN STYLE`).

The smallest distance is drawn also when the vehicle passes. The number goes outside the swept path, joined to its line by a thinner one. With a minus sign, the vehicle touches, and the number says how far that line would have to be moved for the vehicle to pass: "-0.08 m" is 8 cm. It is measured from the point of the line that goes in the most to the side of the vehicle through which the line comes out: for a curb, the outer side of the wheel that climbs it; for a wall, that of the body. Where the path starts or ends, as at a loading dock, it is how far the line is past the back or the front of the vehicle, if that is less. What lies wholly inside the swept path, such as a post, a parked car or an island, is measured toward where it would have to be moved the least for the vehicle not to touch it, and so is a line of up to 8 m, whole or in pieces, that crosses it from side to side. For a longer one, it is the width that it crosses, and it would have to be moved more than that. After moving something, repeat the command: if the vehicle also passes on its other side, that may not be enough. The number is rounded to the centimeter on the safe side: 0.339 m is written "0.33 m". Where it passes closest, the outline of the vehicle is drawn too.

**What counts.** What is visible in model space counts, also inside blocks and external references. Layers that are off or frozen do not count, nor does what the clipping of a block or a reference hides, what Steerline drew, texts, dimensions or points. A closed line and a fill count by their edge: a vehicle that starts inside and does not cross it does not touch them. A circle of up to 0.30 m in radius counts whole, as a post, also if it is a fill or a polyline.

**What cannot be compared.** It is reported, and never taken as clear:

- "3 objects on the selected layers cannot be compared.": they are usually images, meshes, 3D solids or objects of other programs.
- "Layer WALL has no visible lines.": it is off or frozen, a clipping hides it, it was left without lines or it no longer exists.
- "External reference not loaded: street.": it might bring something on the selected layers, and it is not in the drawing.

If something in a list could not be compared, its smallest distance is drawn only if it falls short of the clearance: one that meets it might not be the smallest. If there is no line to compare, the command answers "There are no lines on the selected layers." and changes nothing. If that happens when a path that was already checked is redrawn, the message is the same, and the path is left without marks. They come back the next time it is redrawn with some line to compare.

**What is up to you.**

- **Mirrors.** The width of the manufacturers' vehicles does not include them, and that of the design vehicles may not. The clearance to obstacles has to cover them.
- **Heights.** They are not considered: a low planter and a wall count the same, and an overhanging roof counts as if it came down to the ground.
- **The clearance.** The initial 0.30 m is a starting point, not what a standard requires. Type the one required by whoever reviews the plan.
- **The start.** The vehicle starts straight, with its trailers aligned. If it arrives turning on site, it takes more room: start with a long straight (see "Recommendation: long straights at the start and at the end").

**When it is redone.** The layers and the clearances are saved with the path, and the marks are calculated again each time it is redrawn: with `EDIT`, `REMOVE`, `CONTINUE`, `VEHICLE`, `UNCOUPLE`, `COUPLE`, `SHEET`, `SIMULATE`, `PROFILE`, `STYLE` and `3D`. If you move, delete or add an obstacle, the marks do not change by themselves: **repeat the command**. `COPY` and `BRANCH` do not carry them over to the new path, and `DELETE` removes them together with the path. To remove only the marks, repeat the command and accept the dialog with both lists empty. Each check is undone with a single `UNDO`.

If the path is simulated, both swept paths are compared, the drawn one and the simulated one, and the worse one counts. In an uncoupled path, the parked trailers are also an obstacle for the tractor if it comes back to them, as long as some layer is selected in the list of obstacles.

The dialog opens with what was already chosen for that path. If it has not been checked, it opens with what was last chosen in the drawing. In a drawing where it has not been used yet, it opens with the two clearances of the last time, which are kept in `separaciones.json`, next to the custom vehicles folder.

### 3D vehicles

In **Library**, choose the **3D** view. In a drawing, use **3D view** (`STLN 3D`) and choose an entity of the path. When it places the meshes, Steerline switches the visual style of the view to the Open CAD Studio (OCS) style **Gouraud Shaded + Edges**; you can change it from the view's visual style selector. Switch to an isometric view to see them. Repeat the command to remove the meshes (the visual style does not change when they are removed). In a wireframe style only the lines of the shape show: contours, creases, windows, headlights, door seams and wheels. How cars are described with a shape sheet, and how they are reviewed, is in [3D models](modelos-3d.md).

The meshes go at the poses of the outlines in plan, computed the same way: at the start, at each user click (not at the trail points of a drag), at each reverse cusp, at the intermediate outlines of a followed line (see "Following a line") and at the poses with a warning. The outlines of "Outlines every (m):" in **Style** and those that **Clearance** adds carry no mesh. A path carries at most 200 meshes (5 to 33 poses, depending on the vehicle): if it has more poses, those that fit are drawn, spread along the route and always with the first and the last one. If the path has a simulation, they go at the poses of **Simulate**, also on the stretches that set off again after a click that was not reached. A path that continues another one (`BRANCH`) starts with the units as the other one left them, and so do its meshes. Each articulated unit takes its heading from the calculation engine.

`CONTINUE`, `EDIT`, `REMOVE`, `SHEET`, `SIMULATE`, `PROFILE`, `CLEARANCE`, `STYLE`, `UNCOUPLE` and `COUPLE` keep the meshes and redraw them; `BRANCH` and `COPY` carry them over to the new path. In an uncoupled path, the meshes are those of the complete vehicle up to the point, those of the parked combination, once, at the point, and after that only those of the front unit. A "(no trailer)" vehicle of the library takes the mesh of the front unit of the complete one, with its height. If the vehicle that `VEHICLE` puts in has no height, the meshes are removed. The models are illustrative: they stay within the length, the width and the calculation height of each unit, mirrors included, and only the wheels stick out of the width where the plan already puts them. Each car in the catalog has its own body: hatchback, liftback, crossover coupé, two-door coupé, station wagon, SUV or sedan, and each pickup its single or double cab; the design cars are sedans, SUVs or pickups (AASHTO's P/T and P/B and Alberta's two), and the custom ones, sedans. The RED urban buses carry their colors (red roof and front, white skirt and black windows), without logos or text; the other buses are in soft shades: the manufacturers' ones, with the colors of their sheet or photos, and the design ones, with those of a network of their country; where there are none, with those of any fleet. The meshes go on their own layer, `STEERLINE-VEHICULO-3D`, with the color of each part: **Style** gives them no color, linetype or lineweight, and the poses with a warning are not painted red in 3D (the red stays in the plan). A mesh with more vertices than fit in one OCS entity is split into several.

**Heights.** Each unit carries its overall height, from the ground to the highest point, with the same rules as the other dimensions: the document, where the value is and, if it is derived or taken from another vehicle, the rule. A height is never smaller than the real one: between two possible values, the larger one is taken. So, in a tractor-semitrailer, the overall height of the combination given by the standard also applies to the tractor; the 3D model draws the cab up to that height. The sheet shows the height of each unit and its origin (manufacturer, standard, reference or declared), and the details are in [Vehicle heights](alturas-vehiculos.md). In **Create vehicle**, a height you type is recorded as declared; if you change the length or the width of a unit and not its height, the height of the base vehicle is kept as a reference, derived from it. In a custom vehicle file, `height = { metres = 3.5 }` is enough: the sheet shows it as "no source".

### Library and custom vehicle

The library also includes mining, mobile crane and wildland fire engine profiles. See the [manufacturer sheets and turning configuration](fuentes-vehiculos-especiales.md) and the [maneuvering studies for wind turbine blade transport](transporte-palas-eolicas.md).

**Rear steering.** In **Library → Special — Mobile crane → Tadano GR-500EXL**, choose **Front only** or **Front and rear in counter-phase** before driving. In counter-phase the rear axle steers towards the side opposite the front one. With the wheels at full lock, the radius to the center of the outer front tire goes from **10.3 m to 6.0 m**. The simulation keeps the physical 3.80 m wheelbase in both modes. [Sheet and radius convention](fuentes-vehiculos-especiales.md) From the command line, `STLN LIBRARY <id>@CONTRAFASE` chooses counter-phase, and `STLN LIBRARY <id>@BOGIE<unit>=<degrees>` sets the setpoint of the steerable bogie of a towed unit that declares one (for example `@BOGIE2=12,5`, positive to the left).

Trailers with a steerable bogie declared in their sheet show one control per unit in the library. Enter an angle in degrees, positive towards the left of the trailer or negative towards the right. Zero centers the bogie. The setpoint is kept during the maneuver and is saved with the path. Vehicles with fixed rear axles keep their usual controls. [How to declare a bogie in a sheet](transporte-palas-eolicas.md#dirección-del-bogie-en-steerline)

Machinery declares in its sheet how it steers (`[units.rear_steering]`): `kind = "rear-only"` if only the rear axle steers (forklift, reach stacker, combine harvester), `kind = "skid-steer"` if its fixed wheels or tracks steer by skidding, and `kind = "articulated-symmetric"` if it articulates at the center. In center articulation, `joint` is the distance in meters from the front axle to the joint: with it, the two frames are drawn, each with its axle and its part of the body, and the swept path is no narrower than the real machine. Without `joint`, the machine is drawn as a rigid body with the joint at mid-wheelbase, which, entering and leaving curves, can come out narrower than the machine. A motor grader, which steers its front wheels and bends its frame, declares `kind = "articulated-front-steer"`, with the joint `joint` and the lock of the articulation `max_articulation` (in radians); `max_steer` is then the lock of the front wheels on their frame. First the wheels turn and, with them at full lock, the frame bends: at each radius, the machine articulates as little as possible and the tandem stays as far inside the curve as possible. Its two frames are drawn, forward and in reverse; the poses in which the frame goes past its lock, on a route tighter than the minimum turn, go in red.

**Telescoping reach.** The logs of a logging truck rest on two turning bunks, one on the towing unit and another one on the trailer. They are a unit without wheels, which declares in its sheet `kind = "reach"` and `hitch`, the meters that the hitch of the reach lies behind the bunk of the towing unit; the trailer is the next unit, and turns on the other bunk. The reach lengthens and shortens in the curves: the distance between the two bunks (`towed_from_hitch` of the logs) does not change. The reach guides the front axle of the trailer (`steer_axle`) or, if it has none, the axles that run under its bunk: they always point to that hitch, in reverse too. With the vehicle straight, the reach is 0.5 m or longer; the front axle of the trailer sits at the bunk or ahead of it, 0.5 m or more ahead of the rear one, and the trailer has no rear steering of its own. In **Create vehicle**, the copy of a logging truck changes `hitch` in the **Reach hitch, behind the load bunk (m)** box.

**Axles that steer with the articulation.** The last axle of the 25 m Danish bus steers opposite to the articulation that joins it to the body ahead. Its sheet declares it on its unit with `kind = "by-articulation"` and `ratio`, how many times that articulation: 0.92 on that bus. `ratio` is greater than 0 and at most 2, and the wheels do not go past 60°.

**T-shaped plan.** A unit whose plan is not a rectangle declares it in its sheet with rectangles centered on its axis, each with `from` and `to` (meters behind the front of the unit) and its `width` (`[[units.body]]`): they must cover the whole length without gaps (they may overlap), the widest one measures the width of the unit (`width`), at each axle they are no narrower than its wheels pointing straight, and their corners are sharp (`corner_chamfer = 0`). The wheels that steer must be covered also when turned: the Kalmar DRG450 carries over its rear axle a rectangle that covers its wheels at any angle. The swept path, the outline of the unit in plan and the 3D model follow that shape (on the Kalmar, also the side view), and the swept path is never narrower than that shape. A copy made with **Create vehicle** is computed with the rectangle of its length by its width, wider than the T.

The **Library** button (`STLN LIBRARY`) opens the library dialog, with a filter by category or standard, a **Side / Plan / 3D** selector and a reference sheet. The **Create vehicle** button (`STLN CUSTOM`) opens the dialog to define a custom vehicle from another one. A file in the user folder that is an earlier version of an included vehicle (same id) is ignored and the included one is used. Each articulated vehicle, included or custom, also comes with its version without trailers at the end of the list: "{name} (no trailer)", with id `{id}-sin-remolque`; it is chosen and driven like any other, and it is not added if another vehicle with that id already exists.

In the **Turning and configuration** part of the library's reference sheet, the **Radius to the outer front tire edge** is measured at the outer edge of the outer front tire of unit 1, at full steering lock and in the chosen steering mode. Where the source measures its radius at the center of the tire's contact patch or does not say where, this one lies about half a tire width outside the published radius (the Yutong E12, 10.12 m with 10.0 m published). The **Vehicle** list shows only the name: since 1.0.3 the library has no **Columns…** button, and the `columnas-biblioteca.txt` file where that button saved its choice is no longer read.

### Drawing units

Steerline computes in meters and, unless it is told otherwise, takes the unit of the drawing from its `INSUNITS` variable. If the drawing declares no unit (`INSUNITS` = 0) or declares one that is not known, Steerline computes as if the drawing were in meters.

Many metric drawing templates declare millimeters or centimeters even though the streets are drawn in meters, and then the vehicle comes out 1000 or 100 times larger than the street. That is what the **gear** at the end of the ribbon is for: the **Settings** button of the group of the same name (`STLN SETTINGS`) opens the **Steerline settings** dialog, whose **Units** section has the **Drawing units** list:

- **From the drawing**, the default option: as explained above.
- **Millimeters**, **Centimeters**, **Meters**, **Kilometers**, **Inches**, **Feet**, **Miles** or **Yards**, the units that OCS offers, and in its order: the new paths are drawn in that unit, whatever the drawing declares.

The paths already drawn keep the scale with which they were drawn. The other sections of the dialog are **Standard**, the side friction table (see "Side friction standard"), and **Style**, which sets how the paths are drawn (see "Style").

The choice is saved **in the drawing**: each drawing has its own, and it travels with the file. It goes in a record of its own (`UNITS`, in the `STEERLINE/SETTINGS` dictionary of the drawing), apart from the paths, and `INSUNITS` does not change. The unit is saved as its `INSUNITS` code (6 is meters, 2 is feet); the drawings saved earlier with meters, centimeters or millimeters are read the same. Saving it is a single undo step and leaves the drawing modified; if you also change the style in the same dialog, both go in that same step. Accepting the dialog without changing anything writes nothing. A drawing without that record, like all earlier ones, behaves exactly as before. If the record cannot be read, Steerline follows `INSUNITS`.

Each path saves the scale with which it was drawn, so `CONTINUE`, `BRANCH`, `COPY`, `EDIT` and `VEHICLE` redraw it and continue it with that scale even if `INSUNITS`, or the unit chosen in Settings, changes later. Accepting the dialog with some change discards the drive kept for resuming, like the other commands that write to the drawing: the next one starts with the new unit. Cancelled, or accepted without changes, the dialog does not discard it: **Free**, **Straight**, **Arc** and **Reverse** resume it where it was.

### Side friction standard

The **Standard** section of the **Steerline settings** dialog has the **Side friction table** list, with the standard from which **Simulate** and **Speed profile** take the friction when their box is left empty:

- **MOP (Chile)**: based on the MOP *Manual de Carreteras*, Volume 3; from 25 to 100 km/h.
- **AASHTO (USA)**: based on AASHTO, *A Policy on Geometric Design of Highways and Streets*, 7th edition (2018); from 15 to 130 km/h.
- **Norma 3.1-IC (Spain)**: based on the Norma 3.1-IC Trazado (Orden FOM/273/2016); from 40 to 140 km/h.
- **Sétra 2006, confort (France)**: derived from the minimum radii of the Sétra's *confort* threshold, *Comprendre les principaux paramètres de conception géométrique des routes* (2006), because France does not publish a side friction table; from 50 to 130 km/h.
- **DM 2001 extraurbane (Italy)**: based on Italy's DM 5 novembre 2001, *Norme funzionali e geometriche per la costruzione delle strade*, row of the extra-urban roads (types A, B, C and F); from 40 to 140 km/h.
- **DM 2001 urbane (Italy)**: based on the same table of the DM 5 novembre 2001, row of the urban roads (types D, E and F); from 25 to 80 km/h.
- **Kozorei (Japan)**: based on the table of the commentary on the 道路構造令 that the MLIT reproduces, «道路構造令について（３）～道路構造の各規定～», section «４ 線形», p. 77, «表 最小曲線半径の算定値»; from 20 to 120 km/h.
- **Gujo Gyuchik (Korea)**: based on Table 5-1 of the MOLIT commentary on the 도로의 구조·시설 기준에 관한 규칙 (해설, December 2021), p. 225; from 20 to 120 km/h.
- **CJJ 37-2012 (China)**: based on Table 9 of the explanation of clause 6.2.2 of the CJJ 37-2012, China's standard for urban roads, row of the limit value of the minimum radius with superelevation; from 20 to 100 km/h.
- **NOM-004-SEDATU-2023 (Mexico)**: based on Table 29 of the NOM-004-SEDATU-2023, «Estructura y diseño para vías urbanas»; from 30 to 80 km/h.
- **SCT 2018, intersecciones (Mexico)**: based on Table VII.11 of the SCT's *Manual de Proyecto Geométrico de Carreteras* (2018 edition), the one for curves at intersections, by speed on the turning roadway or ramp; from 25 to 70 km/h. For the open road, the manual gives AASHTO's values: use **AASHTO (USA)**.
- **DG-2018 (Peru)**: based on Table 302.02 of the MTC's *Manual de Carreteras: Diseño Geométrico* DG-2018, the one of minimum radii and maximum superelevations, which gives the same friction with each maximum superelevation; from 30 to 130 km/h. At channelized intersections, the manual's Table 502.04 allows more, from 0.31 at 25 km/h to 0.16 at 65 km/h: write that value in the **Side friction** field.
- **DNER 1999 (Brazil)**: based on Quadro 5.4.3.1 of the DNER's *Manual de projeto geométrico de rodovias rurais* (IPR 706, 1999), the one of the maximum admissible side friction coefficients, a single friction with any maximum superelevation; from 30 to 120 km/h. For intersections, Tabela 41 of the DNIT's *Manual de projeto de interseções* (IPR 718, 2005) gives, from 30 to 70 km/h, AASHTO's values: use **AASHTO (USA)**.
- **MRWA 2026 (Western Australia)**: based on Table 7.5 of Main Roads Western Australia's *Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design* (June 2026), its desirable maximum column, a single table for cars and trucks, because Main Roads designs every road for trucks; from 30 to 110 km/h.
- **Austroads 2026 (Australia)**: based on Table 7.5 of Austroads' *Guide to Road Design Part 3: Geometric Design* (edition 4.0, June 2026), its desirable maximum column for cars; from 40 to 130 km/h. In Western Australia, Main Roads' supplement replaces it: use **MRWA 2026 (Western Australia)**.
- **VGU 2024 (Sweden)**: based on the formula of the design side friction of Trafikverket's VGU (*Vägars och gators utformning: Krav, Grundvärden*, publication 2024:148, section 3.1.3), that of soft driving; from 10 to 130 km/h.
- **LO 30/2013 (Finland)**: based on Taulukko 2.5 of *Tien suuntauksen suunnittelu* (Liikenneviraston ohjeita 30/2013), its column «Hyvä/tyydyttävä» (good and satisfactory level), the one with the lower friction; from 30 to 120 km/h.
- **WR-D-24-2 (Poland)**: based on formula (6.2.1) of the street guidelines WR-D-24-2, *Wytyczne projektowania ulic. Część 2* (2026), with the friction of class GP, the lower one, from 60 to 80 km/h; from 30 to 80 km/h. It is for streets only: on roads outside towns, the WR-D-22-2 makes the friction depend on the superelevation too.
- **N-V120 (Norway)**: based on Tabell 2.16.2—1 of Statens vegvesen's guide N-V120, *Premisser for geometrisk utforming av veger* (2022), its row for the safety factor 1.10, the one with the lower friction; from 40 to 110 km/h.
- **MOTC 2026 (Taiwan)**: based on Table 3.2 of the highway standard of the MOTC, Taiwan's Ministry of Transportation and Communications (公路路線設計規範, July 2026), its column for the main line, the one with the lower friction; from 20 to 120 km/h.
- **Vejregler 2023 (Denmark)**: based on Figur 7.1 of Vejdirektoratet's manual, *Grundlag for udformning af trafikarealer* (2023), its column for the side friction; from 30 to 130 km/h.
- **BC MoTI 2019 (Canada)**: based on British Columbia's supplement to the TAC guide, *BC Supplement to TAC Geometric Design Guide* (April 2019), with the friction it computes its radii and superelevations with (Table 330.B); from 40 to 130 km/h.
- **RDM 1.3 (Kenya)**: based on Table 3.14 of the *Road Design Manual*, volume 1, part 3 (2025), the row for paved roads; from 25 to 120 km/h. On unpaved roads the manual gives less: write that value in the **Side friction** field.
- **MOPC 2019 (Paraguay)**: based on Table 3.1_18 of the *Manual de Carreteras del Paraguay* (MOPC, 2019 revision), the one of minimum radii; from 30 to 120 km/h. At channelized intersections, the manual's Table 3.1_51 allows more, from 0.31 at 25 km/h to 0.16 at 65 km/h: write that value in the **Side friction** field.
- **PDGJ 2021 (Indonesia)**: based on Tabel 5-18 of Bina Marga's *Pedoman Desain Geometrik Jalan* (Pedoman No. 13/P/BM/2021), the one of the minimum radii; from 20 to 120 km/h. On the turning roadways of an intersection, the intersection guide of 2024, by the same directorate, allows more, from 0.34 at 20 km/h to 0.16 at 80 km/h: write that value in the **Side friction** field.
- **Hanchayot 2020 (Israel)**: based on two guidelines of Israel: up to 50 km/h, Table 4.4 of those for urban streets (*Hanchayot le-tichnun rechovot be-arim*, 2020), and from 60 km/h, Table 5.1 of those for interurban roads (Netivei Israel, 2018); from 30 to 120 km/h.
- **Red Book 2000 (South Africa)**: based on Table 7.12 of the *Guidelines for Human Settlement Planning and Design*, the "Red Book" (volume 2, chapter 7, 2000), the one of the minimum radii of urban roads; from 30 to 120 km/h. The guide that replaced that edition in 2019 gives no side friction.
- **RDG 2023 (Ghana)**: based on Table 7.2 of the *Ghana Road Design Guide 2023* of the Ministry of Roads and Highways, the side friction that it recommends for design; from 20 to 120 km/h. It is the same as the Japanese one, value by value. On the ramps of interchanges, the guide allows tighter curves, without saying with what friction: there, the **Side friction** field accepts another value.
- **SOPTRAVI 1996 (Honduras)**: based on Tabla 3-I-6 of SOPTRAVI's *Manual de Carreteras*, volume 3, *Instrucciones de Diseño* (December 1996), the one of the absolute minimum radii, which gives the same friction with any superelevation; from 30 to 100 km/h. On the curves of an intersection, the manual says that a higher friction is accepted, and gives no figures.
- **HHShN 32-01 (Armenia)**: based on Table 7 of Armenia's construction norms for roads (*Avtomobilayin chanaparhner*, HHShN 32-01-2022); from 40 to 150 km/h. It applies outside towns and villages: on streets, the Armenian rules (HHKN 30-101-2025, Table 9) give 0.01 less from 40 to 60 km/h; write that value in the **Side friction** field.
- **ANE 2019 (Mozambique)**: based on the *Manual de Dimensionamento Geométrico* of the Administração Nacional de Estradas (2019), the smaller of its two tables for paved roads, Tabela 4-3 and Tabela 5-1; from 30 to 120 km/h. On unpaved roads the manual gives less: write that value in the **Side friction** field.
- **HDM 2023 (California)**: based on Figure 202.2 of Caltrans's *Highway Design Manual* (chapter 200, September 2023), with its speeds, in miles per hour, converted to km/h; from 32 to 129 km/h. It is AASHTO's table in miles per hour: from 32 km/h up, **AASHTO (USA)**, the same one in km/h, differs from it by 0.007 at most.
- **RGDM 2011 (Tanzania)**: based on Table 6-4 of the *Road Geometric Design Manual* of the Ministry of Works (2011 edition); from 30 to 120 km/h. From it the manual works out the minimum radii of roads with a bituminous surface; it gives no values for gravel.
- **RDA 2019 (Zambia)**: based on Table A1-2 of the *Low Volume Roads Manual* of the Road Development Agency (volume 2, November 2019), the row for paved roads; from 30 to 120 km/h. On a street, the manual gives less at 30 and 40 km/h, 0.19 and 0.18, and on unpaved roads, less at every speed: write that value in the **Side friction** field.
- **LVRM 2020 (Malawi)**: based on Table A1-2 of the *Low Volume Roads Manual*, volume 2 (2020), the manual for roads and streets with little traffic, the row for paved roads; from 30 to 120 km/h. On unpaved roads the manual gives less, and so it does on urban streets at 30 and 40 km/h, 0.19 and 0.18: write that value in the **Side friction** field.
- **ERA 2013 (Ethiopia)**: based on the *Geometric Design Manual – 2013* of the Ethiopian Roads Authority, the smaller of its two tables for paved roads, Table 8-1 and Table B-1; from 20 to 120 km/h. On unpaved roads the manual gives less: write that value in the **Side friction** field.
- **MRB 2013 unpaved (South Sudan)**: based on Table 6.13 of the *South Sudan Low Volume Roads Design Manual* (volume 1, 2013) of the Ministry of Roads and Bridges, the row for unpaved roads; from 20 to 80 km/h. For paved roads the manual gives only ranges, and its minimum radii are those of Ethiopia's manual: use **ERA 2013 (Ethiopia)**.

The tables of Japan, Korea and China are comfort values, for the curves of a road, and Ghana's repeats the Japanese one: at maneuvering speed they are the lowest. In a 15 m curve without superelevation, those of Japan and Ghana give 16.9 km/h, those of Korea and China, 17.5 km/h, and the others, from 18.0 km/h (the DG-2018, the LO 30/2013, the BC MoTI 2019 and the RGDM 2011) to 24.7 km/h (the SCT).

The tables and their sources are in [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md). For another standard, type the value that standard calls for in the **Side friction** box.

**Where it is saved.**

- The standard is saved **in the drawing**, in the `STANDARD` record of the `STEERLINE/SETTINGS` dictionary, next to that of the units. Saving it is a single undo step and redraws nothing.
- The chosen standard, once saved, also becomes the default one, in `norma.txt`, next to `vehiculo-actual.txt`. A drawing without a saved standard, or with a damaged record, uses the default; on installation, or if `norma.txt` does not name a table this version knows, it is MOP. With a table that a newer Steerline saved, **Simulate** and **Profile** give an error and do not start.
- The first simulation or the first profile accepted in a drawing without a standard saves it in the drawing, in the same undo step: from then on, that drawing keeps it even if the default changes.
- Each simulation and each profile saves the standard with which it was computed, so changing the standard of the drawing does not change what is already drawn: to use the new one, simulate again or draw the profile again. The simulations and the profiles saved before there were standards use the MOP table, as always.

### Recommendation: long straights at the start and at the end

Start and end each path with **straights of several wheelbases**. The vehicle starts with its axles and articulations aligned; if the first turn comes right away, the initial swept path does not represent a vehicle that was already in a steady state. The same on the way out: a long final straight lets the vehicle straighten and shows the complete sweep of the tail.

## Commands

They all start with the word `STLN`, followed by the action, in English in every language, and are not case-sensitive. In the OCS command line, Space ends what you type, like Enter, so they are typed in two parts: `STLN` and Space (or Enter) asks "Action <DRIVE>:", and the action (for example `TEMPLATE`) with Space or Enter runs it. Enter alone drives, like `STLN DRIVE`, and a click in the drawing starts driving at that point. `LIBRARY`, `VEHICLE` and `CUSTOM` then ask for the vehicle id, which ends with Enter, because there Space types a space; Enter without it opens their dialog. With `>` in front, Space does not end the line and the whole command is typed at once: `>STLN LIBRARY <id>`. OCS also suggests the Steerline commands as you type: Enter or Space runs the highlighted one. The **Commands** button, next to the gear in the "Settings" group of the ribbon (`STLN COMMANDS`), opens the **Steerline commands** dialog, which lists them in two columns: the command and, beside it, what it does, in one line. It is for reference only: it has no fields, it closes with **Close** or Escape and it writes nothing to the drawing. Pressed in the middle of a drive, it resumes the drive where it was when it closes, like the **Steering** dialog. In the **Path** group of the ribbon, **Free** and **Straight** are in one column, and **Arc** and **Reverse** in the next. **Steering**, **Template** and **Style** no longer have a button on the ribbon: they remain as commands (`STLN STEERING`, advanced setting; `STLN TEMPLATE`, standard turn; `STLN STYLE`, which opens the dialog of the gear). **Edit**, **Remove segment**, **Uncouple**, **Couple** and **Delete** are in the **Edit** menu of the ribbon, in that order: the face of the button shows the icon and the name of the last one chosen (at first, **Edit**) and runs it when pressed.

| Command | What it does |
|---|---|
| `STLN` | Asks for the action: the word runs it, Enter drives and a click starts driving at that point. |
| `STLN DRIVE` | **Drive** button: drives the current vehicle over the plan (see "How to use it"). |
| `STLN FOLLOW` | **Follow line** button: the current vehicle drives along a line already drawn (see "Following a line"). |
| `STLN CONTINUE` | Asks for an entity of a drawn path and continues it from where it ended. |
| `STLN BRANCH` | Menu of the **Continue** button: asks for an entity of a path and starts a **new** path at its final pose, with the same vehicle and the units as it left them (see "Continue as new and copy"). The original does not change. |
| `STLN COPY` | Menu of the **Continue** button: asks for an entity of a path, duplicates it with a new id and the same steps, and continues the copy. The original does not change. |
| `STLN FREE` / `STLN STRAIGHT` / `STLN ARC` | **Free**, **Straight** and **Arc** buttons: resume the drive in progress in that mode (see above). |
| `STLN REVERSE` | **Reverse** button: resumes the drive in progress with the direction of travel switched, in the same mode; in reverse, the center of the rear axle goes to each point (see "Reverse", above). |
| `STLN STEERING` | Advanced setting: opens the dialog with the turning radius of Free and Arc for the following clicks. It no longer has a button on the ribbon. |
| `STLN EDIT` | **Edit** menu, **Edit**: asks for an entity of the path, then for the point of the route you want to move (the one closest to the click) and its new position, with a preview. Redraws the whole path from the saved data, even if you have deleted some of its entities. A click that is no longer reached after the change is not lost: the vehicle skips it and goes to the next one, and a red line runs from where it skipped it to the click. A **Straight** click that the vehicle only comes close to, because after the change it asks for a turn tighter than the minimum, is marked in the same way. It can be moved like the others and, if another change reaches it again, the route goes through it once more. |
| `STLN REMOVE` | **Edit** menu, **Remove segment**: asks for an entity of the path and removes its last segment (redraws it with the ones left) or, if its last click is not reached, that click. A path of a single segment is not shortened: it is removed with `STLN DELETE`. |
| `STLN VEHICLE [id]` | **Change vehicle** button: opens the library (the **Library** dialog, with the title "Vehicle library — Change vehicle") and redoes, with the chosen vehicle, the path that was selected when the button was pressed or, if not exactly one path was selected, the one chosen afterwards. The path keeps its id, its start and its clicks with their modes (reverse included), which are solved again with the new vehicle, and it is replaced in a single `UNDO`. A click that the new vehicle no longer reaches is marked in red, as with `EDIT`; if no segment is left, it says so and asks for another path. Cancelling the dialog changes nothing, and the current vehicle, the one you drive with, does not change either. With `id`, it uses that vehicle without opening the library and asks for the path. |
| `STLN UNCOUPLE` | **Edit** menu, **Uncouple**: asks for the path ("Select the path to uncouple:") and then for the point ("Select the uncoupling point:"): the start or a click, marked as in **Edit**. The nearest one is taken. Up to the point the combination goes as a whole; the trailers are left parked there, once (silhouette and `3D` model) and inside the swept path, and after that the tractor goes on alone, along the same clicks. The wheel tracks of the trailers end at the point. At the start, the trailers stay where they start. `SIMULATE` does the same. It is undone with a single `UNDO`; uncoupling again moves the point. `EDIT`, `REMOVE` and `VEHICLE` keep the point as long as its click is still there, and `VEHICLE`, also as long as the new vehicle has a trailer; if that click is not reached, the combination goes whole to the end. `CONTINUE` and `COPY` go on with the tractor alone and keep the point; `BRANCH` starts with the tractor alone. With a rigid vehicle it gives the error "The vehicle has no trailer." and asks for the path again. To drive like this from the start, choose that vehicle: each articulated vehicle comes with its version without a trailer in the library (`STLN LIBRARY {id}-sin-remolque` or the list of `STLN LIBRARY`), and it also works in `STLN VEHICLE {id}-sin-remolque`. |
| `STLN COUPLE` | **Edit** menu, **Couple** ("Select the path to couple:"): draws the whole path again, in a single `UNDO`. That of a "(no trailer)" vehicle (an uncoupling from an earlier version, or drawn with that vehicle of the library) is redone with `{id}`, from the library or from the user folder; if it is not there, it gives the error 'There is no vehicle with id "{id}".'. One that is not uncoupled gives the error "The path is not uncoupled." and asks for the path again. Uncoupling and coupling delete the simulation, like `VEHICLE`. |
| `STLN SIMULATE` | **Simulate** button: asks for an entity of the path (or takes the selected one), opens its **Simulate** dialog (speed, lock-to-lock time, superelevation and friction) and draws the simulation on top, on `STEERLINE-SIMULACION` (see "Simulate"). Simulating it again replaces it. |
| `STLN PROFILE` | **Profile** button: opens the **Speed profile** dialog (maximum and starting speed, acceleration, deceleration, superelevation, friction and mark spacing), asks for an entity of the path and the point of the graph, and draws its speed profile on `STEERLINE-VELOCIDAD` (see "Speed profile"). Requesting it again replaces it. |
| `STLN CLEARANCE` | **Clearance** button: asks for an entity of the path (or takes the selected one), opens the **Collisions and clearance** dialog (the layers of curbs and those of obstacles, and the clearance to each) and marks on `STEERLINE-CHOQUES` what the vehicle touches, what is closer than the clearance, and the smallest distance (see "Collisions and clearance"). Repeating it replaces the marks. |
| `STLN SHEET` | **Sheet** button: asks for an entity of the path and a point (the lower left corner of the sheet) and draws the sheet of its vehicle next to the path (see "Arrows and sheet"). Requesting it again moves it: a path has a single sheet. |
| `STLN STYLE` | No button of its own: opens the **Steerline settings** dialog, the one of the gear, whose **Style** section has the color, the linetype and the lineweight of each component, the fill of the swept path and the outlines by distance; when the dialog is accepted, a new style is saved in the drawing and all its paths are redrawn (see "Style"). |
| `STLN TEMPLATE` | Standard turn (no button on the ribbon): opens the "Turn template" dialog (angle, side and radius), asks for the start point of the center of the front axle and the direction, and draws a standard turn of the current vehicle (see "Turn templates"). |
| `STLN CORNER` | **Corner** button: opens the "Corner turn" dialog (angle, side, radius, entry and exit distances, labels), asks for the start point of the center of the front axle and the direction, and draws a turn of any angle (see "Corner turn"). |
| `STLN DELETE` | **Edit** menu, **Delete**: removes a path: all the entities that carry its id, and its saved record, the sheet included. |
| `STLN 3D` | **3D view** button. Toggles the meshes on a drawn or simulated path. |
| `STLN LIBRARY [id]` | Without `id`, opens the library with a filter by category or standard, dimensioned views and a reference sheet. With `id`, sets the current vehicle. The selection is remembered when OCS is reopened (in `vehiculo-actual.txt`, next to the custom vehicles folder). If the saved vehicle is missing, Steerline uses the Yutong E12. |
| `STLN CUSTOM [base id]` | Opens a dialog to define a custom vehicle from the vehicle `base id` (without it, from the current vehicle). It asks for the name of the new vehicle and its dimensions per unit (the id is built automatically, with the prefix `propio-` and the name). Once saved, it becomes the current vehicle. |
| `STLN SETTINGS` | **Settings** button (the gear, in the "Settings" group at the end of the ribbon): opens the **Steerline settings** dialog, with the drawing units of the new paths, the side friction standard and the style of the paths, and saves in the drawing whatever changes (see "Drawing units", "Side friction standard" and "Style"). |
| `STLN COMMANDS` | **Commands** button, next to the gear: opens the **Steerline commands** dialog, with each command and what it does, for reference only. It writes nothing to the drawing; pressed in the middle of a drive, it resumes the drive when it closes, like **Steering**. |

There is also an internal command, `STLN FINISH <n>`, which the plugin sends by itself when you press Enter, to write to the drawing; you do not need to type it. Another internal command, `STLN RESUME`, is sent by the **Steering** dialog when it closes, to resume the drive in progress; you do not need to type it either. Another internal command, `STLN PICK <action>:<id>`, is sent by the library dialog that opens when the current vehicle is no longer there, to set the chosen vehicle and go on with the command that needed it; you do not need to type it either. When the path is chosen, **Simulate** sends `STLN SIMULATE <id>`, and **Clearance**, `STLN CLEARANCE <id>`, which open the dialog of that path; you do not need to type them either.

### Following a line

With the **Follow line** button (`STLN FOLLOW`), the current vehicle drives along a line that is already in the drawing: a line, an arc, a polyline, a spline or a civil alignment, the centerline of a road with its curves and its spirals. One click selects it, and the vehicle starts aligned with it at the end nearest to that click, measured along the line, and drives to the other end, with the center of the front axle on the line. A closed line is driven once around, from the click and in the direction in which it was drawn, or from a little further back if the click is so close to a corner that the vehicle has no room to take it; as the vehicle starts aligned, the swept path of its first meters comes out narrower than that of one that was already turning. A circle or an ellipse cannot be followed: draw a roundabout as a closed polyline. Everything is drawn in a single `UNDO`.

- **How far it strays.** Where the line does not turn tighter than the vehicle, the center of the front axle runs on it: it strays less than 1 cm on going from a straight into a curve with a 15 m radius, and even less into wider ones. Gentle vertices between two straights, such as those of a curve drawn with short straights, are rounded, passing about 5 cm from them, or as far as its minimum radius asks for. A turn tighter than the vehicle, such as a sharp corner, is taken on the inside at its minimum radius, as a driver would, and the vehicle comes back to the line. If that does not fit, as in a U-turn narrower than its turning circle, it runs wide by what is lacking and comes back to the line; two opposite turns very close together, such as a jog in the line, are taken together, in an S. Drawing errors are not driven: a knot of less than 2 m of line, a hook of less than 1 m at the end or the overlap of two badly joined lines. If the line ends before the vehicle can come back to it, the path ends where the vehicle got to, near the end of the line. If the line turns so much that the vehicle strays too far from it, the command answers "The vehicle cannot follow that line." The radius set in **Steering** does not count.
- **What you get.** It is a path like the others: it can be continued, also in reverse, simulated, given a speed profile and changed to another vehicle with `VEHICLE`, which drives the same line with the other one, if it can follow it. It has a single click, at the end of the line: `EDIT` and `UNCOUPLE` offer that point and the start one. On a closed line both are in the same place: ahead of it, where the vehicle sets off, the start is selected, and behind it, where the vehicle arrives, the end. With `EDIT`, moving either of them inwards shortens the line, and outwards extends it. The path carries outlines no more than 25 m apart and, with `3D`, a model at each one as long as they fit (see "3D vehicles"); on a line longer than 1 km they are further apart, in 40 parts. In a simulation, the vehicle is compared with the line every 25 m at most: if at that speed the steering wheel cannot turn as far as the line asks and the vehicle is off it by more than the reach tolerance, it sets off again from the line there, with one more outline.
- **Limits.** The line can be up to 12 km long with a vehicle of one unit, 6 km with one of two (a tractor with its semitrailer) and less with more trailers, because the calculation of the swept path grows with them. The path keeps the points of the line and not a link to it: if the line changes later, the path does not, and the line has to be followed again. Of what Steerline draws, only the route of another path can be followed. As long as it is not continued, that of a followed line stands for the line itself, so another vehicle drives it with another click on it, also if OCS copied or moved it.

### Continue as new and copy

The **Continue** button has a menu with three ways of continuing a path, all with a single `UNDO` and, except the first one, without touching the original:

- **Continue** (`STLN CONTINUE`): adds the new points to the same path.
- **Continue as new** (`STLN BRANCH`): a new path, with its own id, that starts at the final pose of the chosen one (the center of the front axle and its heading) with the same vehicle. Its outlines start with the units **as the original left them**, not aligned: an articulated truck that ends turned stays turned, so the swept path is continuous. Those poses are saved with the new path (the `initial_units` field, which is optional: without it, or in the paths that start aligned, the vehicle starts aligned). If you then change its vehicle with `VEHICLE`, the poses are discarded and the path starts aligned, because they were those of another vehicle. `UNCOUPLE` does not change them. From an uncoupled path, `BRANCH` starts with the front unit alone (the "(no trailer)" vehicle), as the end leaves it. `COUPLE`, in a path uncoupled by an earlier version, discards them, like `VEHICLE`. If you finish with Enter without any point, nothing is drawn.
- **Copy and continue** (`STLN COPY`): duplicates the path with a new id and the same steps, and adds to it the points you give. Finish with Enter: the copy is drawn, even if you gave no point. The copy does not carry the sheet, the simulation, the speed profile or the collision marks of the original (they would lie on top of those of the original); neither does the new path of **Continue as new**.

## Arrows and sheet

**Arrows.** The route carries arrows that point in the direction of travel: one every 10 m of travel and, at least, one per segment longer than 3 m. Each arrow is a closed chevron of 1.2 × 0.6 m and is drawn on the layer of the route; you do not need to ask for them.

**Sheet.** `STLN SHEET` draws next to the path the [side view](siluetas-laterales.md) and the [plan](vistas-en-planta.md) of the vehicle, aligned and at the same scale. The side view is that of its 3D model, at its length and its height, with the wheels on its axles. A library vehicle saved without heights, as in an old path, takes for the view those of the library, if its model fits its dimensions. Any other vehicle without heights is drawn according to its type, within its length, and the Unimog U 5023 with the VARUS keeps its own drawing. The shapes of the body are illustrative. Below the view are the dimensions: front overhang, wheelbase, rear overhang, the hitch to each axle of the towed units and the overall length. Below them go the data of the vehicle in a text table (name, measurements, and angles in degrees with 1 decimal); a long value, such as the source, carries on in the lines below. If the path has a simulation (`STLN SIMULATE`), the table adds its speed (km/h) and its lock-to-lock time and, if they are not the usual ones, the superelevation and the friction: the set one or, if it is the one from the table of a standard other than MOP, that standard ("Friction: from the AASHTO table"). Without a simulation, a path with Free clicks with speed of earlier drawings shows those of the last of those clicks, as before; a purely geometric path shows no speed data. The measurements are in meters with a decimal point. The height is shown with three decimals and its origin. The texts are in Latin script, because drawing fonts may lack Japanese, Korean or Chinese glyphs: the design vehicles of Japan, Korea and China end their names in "(Kozorei)", "(Gujo Gyuchik)" and "(JTG D20)", and their source gives the title of the rule or the standard in Latin script. The dimensions are lines, ticks and text, not dimension entities.

The sheet is saved with the path (the point, in meters), so `EDIT`, `REMOVE`, `CONTINUE`, `VEHICLE` and `SIMULATE` redraw it in the same place with the new data, and `DELETE` removes it together with the path. Each change is undone with a single `UNDO`.

## Corner turn

`STLN CORNER` (the **Corner** button, in the Path group) places a corner maneuver of the current vehicle anywhere in the drawing: it enters straight, turns the chosen angle with the chosen radius and leaves straight, with labels. It is like the template, but with any angle and with entry and exit lengths of your choice. First the **Corner turn** dialog opens:

- **Turn angle (°)**: a whole number from 3 to 180 (90 by default). With less than 3° the arc is so wide that the calculation engine would take it for a straight (its real floor is 2°).
- **Side**: left or right (right by default).
- **Radius (m)**: that of the center of the front axle. By default, the vehicle's minimum; it can never be smaller (a smaller one is rejected with its reason, and the dialog opens again with what was typed), so the vehicle does not turn tighter than it can.
- **Entry distance (m)** and **Exit distance (m)**: the length of the two straights, from 0.1 m upwards; by default, one vehicle length and two lengths, like the template. A radius or lengths with which a segment would exceed 2 km are rejected with their reason.
- **Labels**: yes or no (yes by default).

Then two points are asked for, as in `STLN DRIVE`: the start point of the center of the front axle and the direction of approach. Turns of more than 90° are split into two equal arcs, as in the templates, so `EDIT`, `VEHICLE` and `SHEET` work on what is drawn as on any path of clicks in Arc mode.

The labels go on the `STEERLINE-PLANTILLA` layer, outside the swept path, with two decimals and a decimal point: the **angle** ("Turn of 60°"), the **radius of the front axle**, the **inner rear wheel** ("R inner rear wheel", the point of its tracks closest to the center, from the entry of the turn onwards), the **entry and exit lengths** (each beside its straight, past the outer edge of the swept path) and the three radii of the templates: **R outer wheel** (outer front wheel), **R outer body** and **R inner**, with the cross at the center and one line per radius. The first three are stacked at the center of the turn, where there is no swept path, if they fit at a legible height (at least 0.4 of the normal one) and without overlapping another label; if not, the block moves outside the swept path, to the back of the turn. The entry and exit labels slide along their straight if they would overlap another text (the lines of the radii may cross them); the **R inner** label moves closer to the center if, with small angles, the tail of the vehicle on the exit would lie on top of it.

The corner is saved with the path as a template with its corner mark, the two lengths and whether it carries labels (earlier records open as before). `VEHICLE` redoes it with the new vehicle and keeps its lengths in meters (the radius, if it was left at the minimum, follows the vehicle; one set below the new minimum rises to that minimum). Like a template, **editing it** (`EDIT`, `REMOVE` or `CONTINUE`) turns it into an ordinary path: Steerline removes the labels. Corners are not simulated with `STLN SIMULATE`. Each corner is undone with a single `UNDO`.

## Style

The **Style** section of the **Steerline settings** dialog (the gear at the end of the ribbon; also `STLN STYLE`) sets how the paths of the drawing are drawn. For each component, **path** (front axle and its arrows), **body** (the swept path), **front wheels** (those of the steering axle of the first unit), **rear wheels** (those of the other axles, the trailers' included), **outlines**, **simulation** (what `SIMULATE` draws) and **clearance** (the dashed line that **Clearance** draws if asked to), you choose:

- **color**: an ACI index from 1 to 255, or `ByLayer`;
- **linetype**: `ByLayer`, `Continuous` or one of the linetypes the drawing already has (Steerline does not load them; load them first in OCS);
- **lineweight**: `ByLayer` or one of the OCS lineweights, from 0.00 to 2.11 mm.

The poses with a warning (articulation over the maximum or a jackknifed vehicle), the clicks that are no longer reached and what the simulation does not reach always go in red (color 1), with the linetype and the lineweight of their component. The collision marks and the smallest distance do not follow the style: they always keep their color and their width (see "Collisions and clearance").

**Swept path fill**: none, solid or hatch (ANSI31, lines at 45°, or ANSI37, crossed at 45° and 135°), in the color of the body, with a **transparency** from 0 to 90 % and, for the hatch, the **spacing** of its lines in meters (0.25 m by default; from 0.01 to 100 m), which holds in any drawing unit. The fill goes on the `STEERLINE-CARROCERIA` layer, one hatch per outer ring of the swept path with its holes as islands, below the contours. Other patterns and gradients are not available.

**Outlines every (m)**: besides the outline of each click and of the poses with a warning, one every X meters of travel, X being the value of that field (from 1 to 1000 m). With 0, the default value, there is only one per click, as always, and those of a followed line and of **Clearance**. It also applies to the simulation, in each of its stretches.

The front and rear wheels stay on the same layer, `STEERLINE-RUEDAS`: they are told apart by the style of each entity, so earlier drawings open the same.

**OK** saves the style, if it changed, in the drawing (in the `ESTILO` XRECORD of the `STEERLINE` dictionary) and redraws all its paths with it, in a single undo step, together with the units if they also changed: a single `UNDO` goes back to the earlier style and drawing. A path whose entities you deleted by hand is not drawn again. From then on, everything that is drawn in that drawing (`DRIVE`, `CONTINUE`, `EDIT`, `VEHICLE`, `SIMULATE`…) uses that style. A drawing without a saved style is drawn all by layer, without fill and with one outline per click, plus those of a followed line and of **Clearance**. If the style names a linetype that the drawing no longer has, that component goes by layer. A value out of range (a color 300, a transparency of 95 %) opens the dialog again with what was typed and the reason ("Not applied: …").

The section also has two buttons. **Save as default** saves what the section shows in `estilo-predeterminado.json`, next to the custom vehicles folder (`%LOCALAPPDATA%\steerline-ocs\` on Windows; `~/.local/share/steerline-ocs/` on Linux and macOS), without touching the drawing. **Use the default** loads that file into the section; it is saved in the drawing when you press **OK**. A linetype of the default that the drawing does not have becomes `ByLayer`.

## Turn templates

`STLN TEMPLATE` draws the standard turn of the current vehicle: an entry straight of one vehicle length, a turn on an arc and an exit straight of two lengths. The length is that of the vehicle from end to end, with its units aligned as they are drawn. In the dialog, choose the **angle** (30, 45, 60, 90, 120, 150 or 180°; 90° by default), the **side** (left or right; right by default) and the **radius** of the center of the front axle in meters; the default radius is the vehicle's minimum, it cannot be smaller and, if you leave it at the minimum, the template follows the vehicle when you change it with `STLN VEHICLE`. A radius with which a segment would exceed 2 km is rejected with its reason, and the dialog opens again with what you typed. Then the start point and the direction are asked for, as when driving.

It serves to compare at a glance what a vehicle needs at a corner or an intersection, without driving it click by click. Besides the route, the sweep and the outlines of the vehicle, the template draws a cross at the center of the turn and three labels, each with a line from the center: **R outer wheel**, **R outer body** and **R inner**, in meters with 2 decimals and a decimal point. **R outer wheel** is the turning radius of the outer front wheel (the outer edge of the tire, at the tightest point of the arc), as the templates of the standards give it; **R outer body**, the point of the body farthest from the center in the turn, and **R inner**, the point of the body or of the wheels closest to the center, exit straight included. If a unit passes over the center, as a long semitrailer in a U-turn, the swept path covers it and there is no **R inner**. Each text runs along its line and reads the right way up: the two outer ones, past the edge of the swept path; the inner one, on the side of the center, before its point.

The template is saved with the path (format 5 or later): `VEHICLE` redoes it with the new vehicle, and `SHEET` and `DELETE` work as always. If the radius you set falls below the minimum of the new vehicle, `VEHICLE` raises it to that minimum. **Editing it** (`EDIT`, `REMOVE` or `CONTINUE`) turns it into an ordinary path: Steerline removes the labels and leaves the clicks as they were. Each template is undone with a single `UNDO`.

## Layers

| Layer | ACI color | Content |
|---|---|---|
| `STEERLINE-RECORRIDO` | 7 | The route of the center of the front axle (in reverse, of the rear axle: one polyline per direction of travel): an open polyline with its arcs as bulges, and its direction arrows. In red (1), the lines to the clicks that are no longer reached. |
| `STEERLINE-CARROCERIA` | 1 | The swept path of the body: closed rings. |
| `STEERLINE-RUEDAS` | 3 | One open polyline per wheel track. |
| `STEERLINE-VEHICULO` | 8 | The [plan of the vehicle](vistas-en-planta.md) at each click; on a followed line, also along it, and with **Clearance**, where it passes closest. In red (1), the poses beyond the articulation limit or in which the vehicle jackknifes. |
| `STEERLINE-VEHICULO-3D` | RGB color per part | Meshes in drawing units for the poses of the vehicle. |
| `STEERLINE-FICHA` | 7 | The vehicle sheet (`STLN SHEET`): outline, dimensions and data table. |
| `STEERLINE-PLANTILLA` | 7 | The labels of a turn template (`STLN TEMPLATE`) or of a corner (`STLN CORNER`): the cross at the center, one line per radius and its text; for a corner, also the angle, the radius of the front axle, the inner rear wheel and the entry and exit lengths. |
| `STEERLINE-VELOCIDAD` | 2 | The speed profile of a path (`STLN PROFILE`): the marks with their speed, the graph and its table. |
| `STEERLINE-SIMULACION` | 4 | The simulation of a path (`STLN SIMULATE`): for each simulated stretch, the route of the front axle, the swept path, the wheel tracks and one outline per click (plus those of a followed line and of **Clearance**). In red (1), the poses with a warning, the stretches with limited steering and the lines to the clicks that are not reached. |
| `STEERLINE-CHOQUES` | 1 | The collision marks (`STLN CLEARANCE`): in red (1), what the vehicle touches; in orange (30), what is closer than the clearance, and the smallest distance with its number, in green (112) if it meets the clearance. The layer is created with the first marks. |
| `STEERLINE-HOLGURA` | 112 | The dashed line around the swept path and the wheels that stick out of it, at the clearance asked for to obstacles, if **Draw the clearance** is checked in the **Collisions and clearance** dialog. The layer is created with the first one. |

The colors in the table are those of the layers; `STLN STYLE` can give each component its own color, linetype and lineweight, and fill the swept path (see "Style").

All the entities carry the `STEERLINE` XDATA with the id of their path. The data of each path (clicks and vehicle, with their sources) is saved in the drawing as JSON in an XRECORD of the `STEERLINE` / `TRAJECTORIES` dictionary; the tests check that the XDATA and the XRECORD survive saving and reopening in DWG and in DXF. A copied and pasted entity carries the id of the path it came from, but it does not work for `CONTINUE`, `EDIT`, `VEHICLE`, `SHEET` or `DELETE`: Steerline gives the error that it is a copy and does not touch the original path. The copy of a route can be followed with `FOLLOW`.

### Accuracy: what is tested

The tests check, with the calculation step of 5 cm:

- on a straight, the swept path has the width of the body (5 mm tolerance);
- in a steady turn, the radius of the outer corner and that of the inner wheel match the geometry within 2 cm;
- on the test routes (straights, circles at the minimum radius, S-curves, hairpins and overlapping loops), each outline of the vehicle, sampled every 2 mm, lies inside the drawn swept path or less than 5 mm from it;
- the distance to obstacles is measured against the same swept path that is drawn, and the distance to curbs, against the tires: compared with a calculation in steps of 4 mm or less, it does not exceed the real one by more than half a millimeter, except if a trailer reverses until it jackknifes, and on the inside of curves it comes out smaller, on the safe side: by 2.3 cm at most, and by 3.8 in reverse;
- in those distances, half a millimeter is the margin of the calculation: a line that far from the vehicle or less counts as touched, and one that falls short of the clearance by less than that still meets it; so 0.2996 m is written "0.30 m";
- at maximum steering, the REDEVU, AASHTO, DG-2018, SCT, DNIT, Austroads, BC MoTI, TPDM and RDM 1.3 profiles reproduce the published radius (on Austroads', the smallest of their templates) with the outer edge of the outer front wheel, with up to 1 mm outside; on Hong Kong's Austin and container vehicle, the radius of the front corner governs, and on British Columbia's four over-length ones, that of the center of the front axle in the 90° turn; those of the Spanish Norma 3.1-IC put the center of the steering axle on their radius, where the *Guía de nudos viarios* measures it, and those of China's JTG D20 too, where its figures measure it (Rc), with the outer front corner outside the radius of their body (Rmax); those of Japan's 道路構造令 and Korea's 도로구조규칙, the center of the contact patch of the outer front wheel, where Japan's 保安基準, Art. 6, and the Korean commentary measure it (the 道路構造令 does not say where it measures); the manufacturers' ones (wheel radius or curb-to-curb diameter), the RED buses included, put on it the center of the contact patch of that wheel, the reading that turns widest, unless their sheet says it measures at the edge of the tire; the Yutong E9, whose track is not published, passes about 4 cm outside, the Mercedes-Benz eCitaro, 3.7 cm, the Citaro K, 5.4 cm, the Volvo Access and Procity of Mexico, 4.7 and 4.8 cm, with their outer front corner outside their bumper radius, the Irizar ie tram 12 m, 5.0 cm, the Eletra Básico Piso Baixo, Básico Piso Alto and Escolar of Brazil, with the curb-to-curb circle of their chassis sheet, 2.9 mm, 7.9 and 7.7 cm, with their outer front corner outside their wall-to-wall circle, and the Heuliez GX, whose sheets give two front tracks, 1.1 and 1.3 mm; the Bluebus 12 m, whose wall-to-wall radius governs, puts the outer front corner on it, and the Mercedes-Benz eCitaro G and the Volvo 7900 Electric Articulated put the outermost point of their rounded front on their body radius, with the corner radius that the figures of their sheets give; the Alexander Dennis buses, whose radius is read at the body, and the Menarini Citymood 12e, whose sheet only gives the wall-to-wall diameter, put on it the outermost point of their rounded front, measured on the plan of their sheets (the 12e's, on that of Karsan's Citymood 12, with the same front), and the Wrightbus StreetDeck and New Routemaster, their outer front corner on the circle of TfL's table, read at the body (the StreetDeck, with its longer front, 5.9 cm outside); the Menarini Citymood 12 puts the center of the contact patch of the outer front wheel on Karsan's curb-to-curb radius, 5.3 cm outside with the file's track; the Citymood 10 turns the equivalent angle of the stop that Daimler publishes for its ZF RL 82 EC axle, 49.317°, and passes outside its wall-to-wall diameter, and no bus with that axle goes beyond it; in the buses type-approved in the EU or in Great Britain, the outermost point of the front stays inside the 12.50 m radius of the legal ring, and with that point guided on that radius no point enters the 5.30 m one; Irizar's ie bus 12 m and ie tram 18 m and the Menarini Citymood 18 turn with that point on the 12.50 m: the ie tram 18 m, with the rounded corners measured on the seat plan of its sheet, the ie bus, whose drawings are not to scale, with the sharp corner, and the Citymood 18, with the rounded corners measured on the plan of Karsan's Citymood 12, with the same front; the ie tram 12 m does not need it: the arc of its rounded corners, measured on the seat plan of its sheet, stays inside the 12.50 m, which its sharp corner would go beyond;
- at maximum steering, the outer edge of the outer front tire of the seven road vehicles with an Australian sheet passes within 12.50 m of the turning center: inside the 25 m diameter circle of Australia's ADR 43/04 (cl. 5.1);
- in the minimum 180° turn of each AASHTO and DG-2018 vehicle (that of the single trailer C2R1 as the manual's tables trace it: with the outer edge of the outer front wheel on its radius from the start of the turn), and in the U-turn of the REDEVU tractor-semitrailer, the inner radius of the model does not lie outside the published one, except on AASHTO's WB-28D: the published one is that of a sustained turn, which the model reaches, and in the 180° turn, which ends earlier, it passes 0.12 m outside;
- each vehicle of Mexico's SCT manual steers the angle of its figure's CTR and traces the figure's 180° turn: its outer front corner passes neither inside the maximum the figure gives nor more than 10 cm outside it, and its inner path does not lie outside the minimum;
- each vehicle of Brazil's DNIT steers the angle of its outer-front-wheel radius, smaller than the RED's: the center of its front axle passes neither inside its RED nor more than 0.33 m outside it; in the 180° turn, its inner path does not lie outside the figure's minimum, except on the O, the OR and the three B-trains, which no angle within that radius brings to it (they pass 0.69, 0.52, 0.57, 1.41 and 1.51 m outside), and its outer front corner passes no more than 3 cm inside the maximum the figures of the VP and the CO give, and 0.26 m inside the O's;
- each vehicle of New Zealand's RTS 18 steers the angle of the smallest radius of its sheets, and the outer front corner of its body, the one that traces the sheets' envelope, passes on that radius, with up to 1 mm outside;
- no vehicle of Sweden's VGU steers more than the standard's angle, 42.5° the rigid ones and 33° the articulated ones; the outer front corner of the body of the rigid ones passes on its printed radius, with up to 1 mm outside, or outside it where the 42.5° govern, and the swept width neither exceeds the printed one nor falls more than 0.5 m short of it, except on the tank truck (0.55 m); on the articulated ones, with the inner side of the combination on the standard's 10.0 m, the farthest corner passes at most 0.32 m from the printed radius, and the articulated bus, at full lock, passes at 12.07 m with a swept width of 6.90 m, against the 12.0 and 7 m printed;
- each vehicle of the Finnish guide puts the center of its front axle on its radius, with up to 1 mm outside, and in the 180° turn of the guide's templates, which four of the six have, it sweeps the width the template draws, from 0.10 m less to 0.15 m more;
- each vehicle of Poland's WR-D-31-1 puts the outer edge of the outer front wheel on its minimum outer radius, with up to 1 mm outside, and in the 180° turn of its plates, the outer front corner does not pass inside the guidelines' corridor and the width it sweeps is no smaller than that corridor's, with a 5 cm tolerance (the farm tractor's is not checked: the guidelines give it no inner radius);
- each vehicle of Norway's N100 puts the outer front corner of its body on its radius, with up to 1 mm outside, and in the 180° turn of the standard's curves it sweeps the width of its own, to within 2 cm, except the modular B-double, whose curve has a smaller radius than the table's, which governs: it sweeps 0.40 m less;
- each vehicle of Taiwan's standard puts the outer face of the outer front wheel on its minimum radius, with up to 1 mm outside, and in the 180° turn of its figures, the outer front corner passes less than 2 cm from the printed radius, and the inner edge, 4 cm or less from its own;
- each Danish design vehicle turns at full lock with the angle that its manual gives, rounded down, or, on the 25 m bus, with the 42° of the circle that its plate draws, which the plate labels as 42 gon, and on the ten whose official plates were measured, the outer front corner passes on the circle of the plate or up to 0.22 m outside; the tail of the 25 m bus, which sets off with its wheels already at full lock, swings out of the entry straight as far as on its plate, to 3 cm, and the tractor-semitrailer, with its outer front wheel on the line of its own plate, sweeps at the exit of a 100 gon turn what the plate draws, to 5 cm;
- on British Columbia's four over-length vehicles, the inner wheel of the last axle passes about 3 m from the center (3.1 to 4.0 m) in the supplement's 90° and 180° turns, each with its radius; and on its two logging trucks, each axle of the trailer rolls where it points without skidding, forward and in reverse, and the units follow the headings of a separate calculation, to less than 0.002°;
- on five Hong Kong vehicles, the swept path passes 10 cm or less from the other two printed circles; on the other six, which print clearances, it stays between the two, except the front corner of the Metro, which passes 0.17 m outside the outer one, on which its diagram draws it; the inner rear wheel of the container vehicle passes 0.33 m outside the path of its own, and the inner side of the 4.57 m car and that of the fire truck, 0.05 and 0.34 m outside the clearance that theirs label;
- on Kenya's bus, the front corner passes 5 cm or less from the printed radius, and the inner side, 0.30 m outside its own in a steady turn and 0.35 m in the 180° one: the three radii of its figure do not come from one angle, and the smallest governs;
- each vehicle of the countries added since December 24, 2026 puts on its standard's radius the point that the standard measures, or the one read where the standard does not say, or, on Ukraine's buses and trucks with trailer, the one that the widths of its table ask for: the inner side (on that country's car and truck), the outer front wheel, the center of the front axle or the front corner of the body, with up to 1 mm outside (9 mm on Ontario's WB-20.5, which turns at the angle its guide gives), and is compared with the other radii, the widths and the templates that the standard prints: the result, with its largest differences, is under "Cómo se comprueban" in its country's part of [fuentes-vehiculos-norma.md](fuentes-vehiculos-norma.md) (in Spanish);
- in a steady turn with the center of their front on the center line of the lane, the Korean small vehicle, truck and semitrailer sweep the width of the widening formulas of their commentary, to within 2 mm, and those formulas give the widening table of the Korean rule;
- in the minimum turn of each vehicle of China's JTG D20, the outer edge of the outer front wheel passes on the outer-wheel radius of its figure (Rw), with up to 1 mm outside, and the innermost trace of the inner wheels passes on the inner-wheel one (Rn) or inside it;
- the steering transition is integrated with a rate-limited steering wheel, and the kinematics follow it within 0.1°;
- with rear-only steering (the reach stacker and the forklift), the body is always tangent to the route of the front axle, whose wheels are fixed, also in reverse, at the cusps and when simulating: on a full-lock Arc after a straight or in an S, the rear wheels go to full lock in the arcs and straight in the straights; they never go past full lock or zigzag, not even 6,000 km from the origin, and the poses are the same with steps of 5 cm, 1 cm and 2 mm;
- each Free click (by clicks or by dragging) ends less than 1 mm from its point;
- in Free by clicks, each click reaches its point with the steering wheel held since the previous click: the body turns rigidly about its turning center, the steering wheel does not change between clicks and jumps at the click, where the route of the front axle breaks and the body does not; a click that asks for more than full lock is rejected, and a tight S, almost at full lock on each side, is accepted even though it exceeds the default steering rate; with a semitrailer, the hitch and the trailer stay continuous at the click; what each tire sweeps as it turns in place stays in the exact swept path and in the preview, also at each reverse click with front-only steering, when the direction of travel changes and, with rear-only steering, where the curve changes; a crane in counter-phase or a skid-steer loader give no jackknife warnings because of the break; Simulate, which does not stop, limits the steering wheel from the click and does not reach the next click; in the speed profile, a turn of 0.18° at the click does not lower the speed, one almost at full lock leaves it close to 0, and at the speed of the profile Simulate reaches the click, and at one and a half times that speed it does not; the machines with frame articulation still arrive in an S, without turning at a standstill;
- in Free by dragging, each click ends less than 1 mm from its point, no segment turns tighter than the turning radius, not even with a zigzag trail tighter than it, and the preview is the same as the click and as what the saved record gives when it is solved again; the vehicle follows the trail without cutting it or zigzagging: an S of ±1.5 m over 20 m passes at no less than 1.45 m with the car, the Yutong E12 and the 12 m bus, with the curvature changing sign no more than twice; a straight cursor that trembles 3 cm gives a straight within 5 cm and 1° of the lane; in a 3.25 m test lane change, its heading stays within 1° of that of the lane from 3 L after the S, with the O 500 U going forward and with the Yutong E12 in reverse, also after moving the previous click 0.5 m or 1 m with `EDIT`, without removing any step;
- when following a line, the center of the front axle of each vehicle of the library stays less than 20 cm from an S of curves of its own minimum radius and less than 10 cm from one of three times that radius, and ends at its end; the O 500 U enters a curve with a 15 m radius within 1 cm; no arc is tighter than the minimum radius; a 90° corner is taken on the inside, a narrow U-turn runs wide only by what is lacking, and a jog, an overlap or a knot of centimeters does not send the vehicle off; a line that it cannot follow is refused;
- the paths of format 12 are solved, edited and simulated the same as before, and those of format 13 of the Caterpillar 140 are still solved with the counter-phase it had then, with their Free clicks turning at a standstill;
- at full lock, the Caterpillar 140 passes the center of its outer front tire at 7.5 m, with the wheels and the frame at their locks, and its two frames sweep from 3.206 to 8.646 m: they cover the real machine in the tightest turn its sheet allows (from 3.379 to 7.500 m);
- with a T-shaped plan, the swept path contains the T at each pose and does not go beyond what the T sweeps by more than the strip it fills between two poses, of just over 1 cm, as in every rectangular unit; in a 90° turn at full lock, to each side, it also contains the corners of its tires, the steering ones turned to full lock; at maximum steering, the corner of the container of the Kalmar DRG450 passes at R3 = 9.400 m and the tail of its counterweight at 8.547 m, outside R1 = 8.250 m;
- the swept path of each vehicle without a T-shaped plan is the same as before the T-shaped plans, and a path of the Kalmar of format 13, with its rectangle of that time, is computed the same as then;
- the swept path is never narrower than the real one;
- on the free routes, the outlines of the vehicle also stay inside the drawn swept path;
- the free preview of a 200 m click takes less than 50 ms (release build).

The paths are saved in format 23: the mode of each step (a click of Free by clicks, which turns the steering wheel at a standstill and goes with it held up to its point, a click of Free by dragging with the trail of the cursor that led to it, a click that follows a line of the drawing, with the line as its trail (since format 23), a dragged click with the pursuit of an earlier version, a step of the pursuit of a drag saved by an older version, geometric Free, Straight, fixed-radius Arc, reverse in a straight line, in a fixed-radius arc or by dragging, the old tangent arc or the earlier Free, of smooth curve) with its superelevation and its side friction, which steps close a user click, whether it was simulated, the settings of its simulation (speed, lock-to-lock time, superelevation, friction and the standard of its table, since format 16) and its reach tolerance, its speed profile if it has one, with the standard of its table, its **Clearance** check if it has one, with the layers, the clearances and whether the clearance is drawn (since format 23), the poses with which its units start if it continues another path (`BRANCH`), in a corner, its entry and exit lengths and whether it carries labels, and the 3D models (`STLN 3D`), if it carries any, with the height of each unit of the vehicle, and the rear steering that each unit declares, with the chosen mode or angle (since format 12, also rear-only steering, skid steering, center articulation with its joint and the axles with a single center wheel; since format 14, front steering with frame articulation, with its joint and the lock of its articulation, and since format 22, the telescoping reach, with its hitch, and the axles that steer with the articulation, with their ratio), and the T-shaped plan of each unit that declares one (since format 15) and the point where the trailer is uncoupled (since format 20). Since format 17, the standard of the table of the simulation and of the profile can also be the table derived from Sétra 2006, which format 16 does not know, since format 18, one of the two tables of Italy's DM 5 novembre 2001 or those of Japan and Korea, which format 17 does not know, since format 19, that of China or one of the two of Mexico, which format 18 does not know, since format 21, that of Peru or that of Brazil, which format 20 does not know, since format 22, one of the two of Australia or that of Sweden, Finland, Poland, Norway, Taiwan, Denmark, British Columbia, Kenya or Paraguay, which format 21 does not know, and since format 23, that of a country added later, which format 22 does not know. Formats 1 to 10 open without rear steering, with their original geometry, and formats 1 to 9, without 3D models; if the vehicle is from the library, `STLN 3D` takes its heights from the library (for a "(no trailer)" vehicle, that of the front unit of the complete one). Formats 1 to 8 open as before: without a profile, with the usual reach tolerance (5 cm), with the vehicle aligned at the start and, the templates, as templates; in formats 1 to 7 each step is a user click, and those of formats 1 to 6 have no simulation. The Free clicks with speed of earlier drawings (which `CONTINUE`, `EDIT` or `VEHICLE` can bring into a drawing of format 9 or later) keep it: they are still solved with the smooth curve, and the geometric Free ones, with their arc to the point; the new Free clicks are saved with the trail of the drag or, by clicks, as a click that turns at a standstill (since format 13; those of format 12, of a single tangent arc or with the pursuit of that time, are still solved that way). The Free clicks of formats 1 to 5, earlier than the smooth curve, are solved with it when the drawing is reopened, so their shape may change. The drawings with the old tangent arc and the templates saved earlier are redone as in the original design; a tangent-arc click tighter than the minimum completes the arc with the minimum radius. An earlier version of Steerline rejects a format newer than its own with the "saved by a newer Steerline" warning: so the format 9 version does not drop the 3D models or the heights, nor does the format 10 version drop the rear steering, the format 11 version the steering modes of the machinery or the center wheels, the format 12 version the new Free clicks, the format 13 version the front steering with articulation, the format 14 version the T-shaped plan, with which it would sweep the whole rectangle, or the format 15 version the friction standard, with which it would simulate with the MOP table, nor does the format 16 version take a path with the Sétra 2006 table, which it does not know, as damaged, nor the format 17 version one with a table of Italy, Japan or Korea, nor the format 18 version one with a table of China or Mexico, nor does the format 19 version draw a path uncoupled at a point as coupled, nor does the format 20 version take a path with the table of Peru or that of Brazil as damaged, nor the format 21 version one with one of the two of Australia or with that of Sweden, Finland, Poland, Norway, Taiwan, Denmark, British Columbia, Kenya or Paraguay, or that of a vehicle with a telescoping reach or with axles that steer with the articulation, nor the format 22 version one with a click that follows a line or with the table of a country added later, nor does it drop the **Clearance** check of a path. The table chosen for the drawing in **Settings** does not go in the paths. In a version that does not know it, earlier than the one that added it, **Simulate** and **Profile** give the error "The drawing's side friction table was saved by a newer Steerline." until another table is chosen in the **Side friction table** list of its **Settings**, which replaces the drawing's. That list opens on the default table, and accepting the dialog without changing it replaces nothing: to use the default table, choose another one, accept, and open **Settings** again to choose the default. Versions earlier than 1.0.3 do not give this error: they simulate and draw profiles with their default table. `EDIT`, `REMOVE`, `VEHICLE` and `CONTINUE` work with free clicks; `VEHICLE` raises the set radius that falls below the minimum of the new vehicle.

The values that are assumed are chosen so that the swept path comes out wider, not narrower: for example, the dual rear wheels of the Yutong E12 are taken with their outer edge at the side of the body. The accuracy against the real vehicle depends on its dimensions: those of the manufacturers' buses come from sheets of other markets, and those of the standards' vehicles are typical design values (see below). In the side view of the standards' vehicles with a double or triple axle (`dg2018-t3s3`, `dg2018-b3-1`, `redevu-bus-clase-b`, `redevu-tracto-semirremolque`, `aashto-su-12`, `aashto-bus-14`, `aashto-wb-12`, `aashto-wb-19` and `aashto-wb-20`), the wheels are drawn at ±0.61 m from the equivalent axle on a double axle, and at 0 and ±1.22 m on a triple axle; on those of the Norma 3.1-IC (`es31ic-autobus-rigido`, `es31ic-vehiculo-articulado` and `es31ic-tren-de-carretera`), at the distances of its Table A3.1: ±0.70 m on the tandem of the rigid bus and of the truck of the road train, ±0.65 m on the trailer, and 0 and ±1.30 m on the tridem of the semitrailer; on those of Korea (`kr-gujo-camion` and `kr-gujo-semirremolque`), at ±0.525 m, the 1.05 m that Figure 1-3 of their commentary draws to scale; on those of Mexico (`mx-sct-…`), at ±0.64 m on the tandem of the tractors and at ±0.61 m on the others, the 1.28 and 1.22 m their figures dimension, with the 1.22 m assumed where they give none (on the truck C, on the first semitrailer of the two longest and on the dolly); on the B4-1 and the T3S2S2 of the DG-2018 (`dg2018-b4-1` and `dg2018-t3s2s2`), at the distances measured to scale on their figures: ±0.85 m on the front pair of the B4-1 and ±0.83 m on the rear one, and ±0.75 m on the tandems of the T3S2S2, which the T3S2S1S2 (`dg2018-t3s2s1s2`), without a figure of its own, also takes; on those of Brazil's DNIT (`br-dnit-…`), at ±0.61 m on the tandem of the OR, at ±0.625 m on those of the BT7, of the tractors of the BT9 and the BTL and of the semitrailer of the CG, and at 0 and ±1.24 m on the triple axles of the CA and of the semitrailers of the BT9 and the BTL; on those of Austroads (`au-austroads-…`), at the distances their figures dimension: ±0.50 m on the tandem of the car's trailer, ±0.70 m on those of the articulated bus and of the B-triple's tractor, ±0.65 m on the other tandems, the dolly's included, and 0 and ±1.30 m on the triple axles, except the B-triple's, at 0 and ±1.25 m; on those of New Zealand's RTS 18 (`nz-rts18-camion-grande`, `nz-rts18-semirremolque` and `nz-rts18-bus-turismo`), where their figures dimension them: at ±0.70 m from the center of the tandem of the large rigid truck and of the tractor; the four axles of the semitrailer, 1.30 m apart, from 1.55 m ahead of its equivalent axle, which the RTS 18 puts 9.4 m behind the kingpin, and the drive and tag axles of the tour coach, 0.95 m ahead of and 0.40 m behind its own; on those of Sweden's VGU (`se-vgu-…`), where their figures dimension them: the first axle of each drive tandem, 0.40 to 0.60 m ahead of its equivalent axle, which the VGU does not put at the center, and the second, 1.30 m behind the first (1.40 m on the 34.50 m train), except the snowplow's, at ±0.70 m; the steered axle of the 3-axle bus that has one, 1.30 m behind the drive axle; the trailers' tandems, at ±0.65 m, the camper trailer's, at ±0.35 m, and that of the farm tractor's trailer, at ±0.75 m; the four axles of the lowboy trailer, from 2.00 m ahead of to 2.00 m behind its own, and those of the 34.50 m train, 1.47 and 0.17 m ahead and 1.57 m behind on its middle semitrailer, and at 0 and ±1.30 m on the last one; on those of Finland (`fi-vayla-…`), at ±0.685 m, the 1.37 m read to scale on their figure, except the trailer of the modular truck, at ±0.90 m, that of the 30.60 m truck, at 0 and ±1.37 m, and the semitrailer and the trailer of the 34.50 m combination, with the other axles behind the first two: the third, 2.055 m from the equivalent axle, and the semitrailer's fourth, 3.815 m; on those of Poland's WR-D-31-1 (`pl-wrd31-…`), where their plates draw them: at ±0.63 m on the three trucks, at ±0.65 m on the 3-axle bus and at 0 and ±1.27 m on the semitrailer; on those of Norway's N100 (`no-n100-…`), where the DWG of its curves puts them: at ±0.635 m on the 3-axle truck and on the three bogies of the truck with trailer, at ±0.625 m on the tractor of the modular B-double and at 0 and ±1.25 m on its two semitrailers, and on the 3-axle bus, the first on its equivalent axle, on which it turns, and the second, 1.27 m behind; on those of Taiwan (`tw-motc-…`), at ±0.60 m, as their figures dimension; on those of Denmark (`dk-vr-…`), where their plates dimension or draw them: at ±0.675 m on the refuse collector, at ±0.615 m on the truck and on the tractor of the special transport, at ±0.63 m on the truck with trailer, at ±0.69 m on the tractor of the modular B-double, at ±0.91 m on its first semitrailer and at 0 and ±1.31 m on the second, at 0 and ±1.07 m on the semitrailer of the tractor-semitrailer, at 0 and ±1.20 m on that of the special transport, and on the 13.7 and 15 m buses, the drive axle on its equivalent axle and the third one, 1.49 and 1.60 m behind; on those of British Columbia (`ca-bc-…`), at ±0.70 m on the semitrailer of the WB-24 and at ±0.61 m on the other tandems; on those of Hong Kong (`hk-tpdm-…`), at ±0.68 m on the fire truck, as its diagram dimensions, and at ±0.61 m on the semitrailer of the container vehicle; on those of Kenya (`ke-rdm-…`), at ±0.60 m on the semitrailer of the DV5, as its figure dimensions, and at ±0.61 m on the other tandems; on those of the Netherlands (`nl-crow-…`), at ±0.60 m on the truck, as follows from the rear overhang CROW gives, and on the tow truck; and, assumed, at ±0.65 m on the other tandems, at 0 and ±1.31 m on the semitrailer, at 0 and ±1.50 m on the farm trailer and at ±0.36 m on the car trailers; on those of the countries added since December 24, 2026, at the distance that their standard prints or that the file of each vehicle gives; on AASHTO's doubles WB-28D and WB-33D, at ±0.64 m on the tractor, as their figures dimension, at ±0.70 m on the first semitrailer of the WB-28D, as its figure draws it, and at ±0.61 m on the others; on the camper trailer of AASHTO's P/T (`aashto-p-t`), at ±0.38 m, the 0.76 m measured to scale on its figure; the manufacturers' vehicles with two or three axles together, at the distances on their sheets; the others in the library, and the custom ones, are drawn with a single axle. It is only the drawing: the swept path is computed with the equivalent axle. More detail in [docs/siluetas-laterales.md](siluetas-laterales.md).

## Vehicle library

It includes three rigid buses with dimensions from the public sheets of their manufacturers:

| Id | Vehicle | Class |
|---|---|---|
| `yutong-e12` | Yutong E12 (ZK6128BEVG), the default | B2 |
| `yutong-e9` | Yutong E9 (ZK6890BEVG) | A1 |
| `mercedes-benz-o500u` | Mercedes-Benz O 500 U | B1 |

And eight design vehicles of the urban standard REDEVU (MINVU, 2009, plates 2.02.402), with their sources and what was derived or assumed in [`docs/fuentes-vehiculos-norma.md`](fuentes-vehiculos-norma.md). The standard itself warns that its radii are typical values, "que no son siempre los más restrictivos para el diseño" (which are not always the most restrictive for design):

| Id | Vehicle | Class |
|---|---|---|
| `redevu-auto-468` | Car, 4.68 m | car |
| `redevu-auto-579` | Car, 5.79 m | car |
| `redevu-camion-2-ejes` | 2-axle truck, 9.15 m | 2-axle truck |
| `redevu-bus-interurbano` | Intercity bus, 12.20 m | intercity bus |
| `redevu-bus-clase-a` | Bus class A, 10.91 m | A |
| `redevu-bus-clase-b` | Bus class B, 13.72 m, tandem rear axle | B |
| `redevu-bus-articulado-clase-c` | Articulated bus class C, 18.29 m | C |
| `redevu-tracto-semirremolque` | Tractor-semitrailer (WB-15), 16.70 m | semitrailer |

And ten AASHTO (2018) design vehicles, in their metric version: a bus, a rigid truck, three tractor-semitrailers, a double semitrailer and four recreational vehicles (a motor home, alone or with a boat trailer, and a car, drawn as a pickup, with a camper trailer or with a boat trailer). AASHTO does not tabulate how far the frame of the tractor extends behind its drive axle, so on the three tractor-semitrailers 1.35 m is assumed, the dimension labeled on the figure of the WB-62 (the same assumption is used on REDEVU's tractor and on many of those of other standards). That value and the rest of what was derived or assumed are in the same document; the sources of the double semitrailer, and what was derived or assumed for it, are in its [sheet](fichas-flota-integral/logistica-portuaria-pesada.md):

| Id | Vehicle | Class |
|---|---|---|
| `aashto-bus-12` | Intercity bus BUS-12 [BUS-40], 12.36 m | intercity bus |
| `aashto-su-12` | 3-axle truck SU-12 [SU-40], 12.04 m | 3-axle truck |
| `aashto-wb-12` | Tractor-semitrailer WB-12 [WB-40], 13.87 m | semitrailer |
| `aashto-wb-19` | Tractor-semitrailer WB-19 [WB-62], 21.03 m | semitrailer |
| `aashto-wb-20` | Tractor-semitrailer WB-20 [WB-67], 22.40 m | semitrailer |
| `aashto-wb-20d` | Double semitrailer WB-20D [WB-67D], 22.04 m | double semitrailer |
| `aashto-mh` | Motor home MH, 9.15 m | motor home |
| `aashto-p-t` | Car and camper trailer P/T, 14.84 m | car with trailer |
| `aashto-p-b` | Car and boat trailer P/B, 12.80 m | car with trailer |
| `aashto-mh-b` | Motor home and boat trailer MH/B, 16.16 m | motor home with trailer |

And nine more AASHTO design vehicles, those that Paraguay's *Manual de Carreteras del Paraguay* (MOPC, 2019 revision, unit 3, "Diseño Geométrico Vial") reproduces from the 2011 edition: the passenger car, the 2-axle truck, five buses and the two long doubles. With the ten above, all those of its table are here except the triple WB-30T, whose turning figure it does not give. The P is 1.92 m high, like a Chevrolet Suburban: the table prints 1.30 m, the height of a low sedan, and the class includes sport utility vehicles, vans and pickups. The WB-28D reaches the inner radius of its figure in a sustained turn; in a 180° one it passes 0.12 m outside it. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `aashto-p` | Passenger car P, 5.79 m | car |
| `aashto-su-9` | 2-axle truck SU-9 [SU-30], 9.14 m | 2-axle truck |
| `aashto-bus-14` | Intercity bus BUS-14 [BUS-45], 13.86 m | intercity bus |
| `aashto-city-bus` | City bus CITY-BUS, 12.19 m | city bus |
| `aashto-s-bus-11` | School bus S-BUS-11 [S-BUS-36], 10.91 m | school bus |
| `aashto-s-bus-12` | School bus S-BUS-12 [S-BUS-40], 12.19 m | school bus |
| `aashto-a-bus` | Articulated bus A-BUS, 18.29 m | articulated bus |
| `aashto-wb-28d` | Rocky Mountain double WB-28D [WB-92D], 29.67 m | double semitrailer |
| `aashto-wb-33d` | Turnpike double WB-33D [WB-109D], 34.75 m | double semitrailer |

And nine design vehicles of Peru's *Manual de Carreteras: Diseño Geométrico* DG-2018 (MTC), with the radii and angles of its 180° turning tables. What was derived or assumed is in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `dg2018-b2` | Two-axle bus B2, 13.20 m | B2 |
| `dg2018-b3-1` | Three-axle bus B3-1, 14.00 m | B3-1 |
| `dg2018-b4-1` | Four-axle bus B4-1, 15.00 m | B4-1 |
| `dg2018-ba-1` | Articulated bus BA-1, 18.30 m | BA-1 |
| `dg2018-t2s1` | Single semitrailer T2S1, 20.50 m | T2S1 |
| `dg2018-c2r1` | Single trailer C2R1, 23.00 m | C2R1 |
| `dg2018-t3s2s2` | Double semitrailer T3S2S2, 23.00 m | T3S2S2 |
| `dg2018-t3s2s1s2` | Semitrailer-trailer T3S2S1S2, 23.00 m | T3S2S1S2 |
| `dg2018-t3s3` | Single semitrailer T3S3, 20.50 m | T3S3 |

And the seven design vehicles of Spain: their dimensions, from Table A3.1 of the Norma 3.1-IC "Trazado" (Orden FOM/273/2016); their minimum turning radius, at the center of the steering axle, from Table 2.3-D of the *Guía de nudos viarios* (Orden Circular 32/12), and, of the two, the greater height. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `es31ic-turismo` | Passenger car, 4.80 m | passenger car |
| `es31ic-furgon` | Van, 6.35 m | van |
| `es31ic-autobus-rigido` | 3-axle rigid bus, 15.00 m | rigid bus |
| `es31ic-autobus-articulado` | Articulated bus, 18.75 m | articulated bus |
| `es31ic-camion-ligero` | Light truck, 10.55 m | light truck |
| `es31ic-vehiculo-articulado` | Articulated vehicle (tractor unit and semitrailer), 16.50 m | articulated vehicle |
| `es31ic-tren-de-carretera` | Road train (truck and trailer), 18.75 m | road train |

And the four design vehicles (設計車両) of Japan, from the table of Art. 4 of the 道路構造令. The table does not say where it measures their minimum turning radius: it is read at the center of the contact patch of the outer front wheel, where the 保安基準, Art. 6, measures the 12 m limit of every vehicle. Nor does it give tracks or the kingpin of the semitrailer: the wheels go at the side of the body, and the kingpin, over the rear axle of the tractor. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `jp-kozorei-turismo` | Passenger car, 4.70 m | 小型自動車 |
| `jp-kozorei-vehiculo-pequeno` | Small vehicle, 6.00 m | 小型自動車等 |
| `jp-kozorei-camion` | Truck, 12.00 m | 普通自動車 |
| `jp-kozorei-semirremolque` | Tractor-semitrailer, 16.50 m | セミトレーラ連結車 |

And the four design vehicles (설계기준자동차) of Korea, from the table of Art. 5 of the 도로의 구조·시설 기준에 관한 규칙, with what its commentary adds to them (해설, MOLIT, December 2021): the minimum turning radius, at the center of the outer front wheel; the truck, with two rear axles; the semitrailer, with four axles, with the kingpin over the rear axle of the tractor, and the tracks of its Figure 1-3, in their probable reading. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `kr-gujo-turismo` | Passenger car, 4.70 m | 승용자동차 |
| `kr-gujo-vehiculo-pequeno` | Small vehicle, 6.00 m | 소형자동차 |
| `kr-gujo-camion` | 3-axle truck, 13.00 m | 대형자동차 |
| `kr-gujo-semirremolque` | 4-axle tractor-semitrailer, 16.70 m | 세미트레일러 |

And three design vehicles (设计车辆) of China: those that the standard for highway alignment, the JTG D20-2017 (Table 2.1.3), shares with the one for urban roads, the CJJ 37-2012 (Table 3.3.1). Their minimum turning radius is that of the JTG D20's minimum-turn figures, at the center of the steering axle, as in Spain; the outer-wheel radius of those figures also sets the front track, which neither standard gives. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `cn-jtg-d20-turismo` | Passenger car, 6.00 m | 小客车 |
| `cn-jtg-d20-camion` | Truck, 12.00 m | 载重汽车 |
| `cn-jtg-d20-bus-articulado` | Articulated bus, 18.00 m | 铰接客车 |

And five design vehicles (vehículos de proyecto) of Mexico, from the SCT's *Manual de Proyecto Geométrico de Carreteras* (2018): the truck C of its Table III.2 and the tractors of its Figures III.11 to III.14, with a rear tandem on every unit. The two longest pull a semitrailer and a trailer, modeled like the WB-20D: a converter dolly, here with two axles, and a second box. The manual's figures give the minimum turning radius, at the outer front wheel, and the CTR, at the center of the front axle, as AASHTO's do, and are read as AASHTO's: each vehicle steers the angle of the CTR, and its front track is fitted so that the outer edge of that wheel passes on the radius. The manual gives neither the other tracks nor the heights: the rear wheels go at the side of the body, except those of the tractors' last box, which open, as on AASHTO's, just enough for the inner path not to lie outside the figure's; the height is the maximum of the NOM-012-SCT-2, which it refers to, 4.25 m. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `mx-sct-c` | 3-axle truck C, 12.50 m | 3-axle truck |
| `mx-sct-de-1890` | Tractor-semitrailer DE-1890, 20.88 m | semitrailer |
| `mx-sct-de-1980` | Tractor-semitrailer DE-1980, 22.41 m | semitrailer |
| `mx-sct-de-2545` | Tractor-semitrailer-trailer DE-2545, 27.40 m | semitrailer and trailer |
| `mx-sct-de-2970` | Tractor-semitrailer-trailer DE-2970, 31.66 m | semitrailer and trailer |

And nine design vehicles (veículos de projeto) of Brazil, from DNIT's *Manual de projeto geométrico de travessias urbanas* (IPR 740, 2010): those of its Tabela 25 and its Figuras 46 to 60. The VP, the CO and the O adapt AASHTO vehicles, and DNIT's earlier manuals (IPR 718, 2005, and IPR 706, 1999) give the same ones; the OR is the long-distance bus, and the others are combinations approved in Brazil, with two semitrailers on the three B-trains. The manual gives two radii of the minimum turn: that of the outer front wheel, which its templates trace along the outer face of the tire, and the RED, at the center of the front axle. Each vehicle steers the smaller of the two angles they give, which on all nine is the wheel's: the outer edge of the outer front wheel passes on its radius, and the front axle turns no tighter than the RED. The wheels go at the side of the body, except the VP's front wheels, which go where its figure draws them, and those of the semitrailers of the CA and the CG, which open 213 and 114 mm per side, just enough for the inner path not to lie outside its figure's; on the O, the OR and the B-trains, whose figures do not close with their own dimensions, no angle that keeps to the wheel's radius reaches it, and, by the maintainer's decision (2026-12-09), the model turns at that radius's angle and passes up to 1.51 m outside it. The height is the legal maximum the manual gives, 4.40 m, and 4.95 m on the car carrier; the VP's is that of REDEVU's 5.79 m car. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `br-dnit-vp` | Light vehicle VP, 5.80 m | Veículo leve (VP) |
| `br-dnit-co` | Conventional truck or bus CO, 9.10 m | Cam./Ônibus conv. (CO) |
| `br-dnit-o` | Long urban bus O, 12.20 m | Ônibus urbano longo (O) |
| `br-dnit-or` | Intercity bus OR, 14.00 m | Ônibus rodoviário (OR) |
| `br-dnit-ca` | Tractor-semitrailer CA, 18.60 m | Carreta (CA) |
| `br-dnit-bt7` | 7-axle B-train BT7, 19.80 m | Bitrem de 7 eixos (BT7) |
| `br-dnit-cg` | Car-carrier tractor-semitrailer CG, 22.40 m | Cegonheiro (CG) |
| `br-dnit-bt9` | 9-axle B-train BT9, 25.00 m | Bitrem de 9 eixos (BT9) |
| `br-dnit-btl` | Long 9-axle B-train BTL, 30.00 m | Bitrem longo/ Rodotr. (BTL) |

And twelve design vehicles of Australia, from Austroads' *Design Vehicles and Turning Path Templates Guide* (AP-G34-23, 2023): those of its Figures 2.1 to 2.12, all but the A-triple, of six units. The guide does not give its vehicles' turn at full lock, only the radii of their templates, measured to the outer front wheel: each vehicle turns on the smallest of its own, with the outer edge of that wheel on its radius (maintainer's decision, 2026-12-21), so its real turn may be tighter. The car towing a trailer turns on its 12.5 m template, not on the car's 6.3 m, and the A-double and the B-triple, on their 15 m ones. The tracks and tires are read on the figures. The height, which the guide does not give, is that of the tallest common vehicle of its class, from its maker's sheet, and without one, the one an official design document of the region prints for a vehicle of its class (maintainer's decision, 2026-12-21): 4.3 m on the semitrailers and their prime movers, that of Freighter's semitrailers; 3.18 m on the car's trailer, that of the Snowy River SRT-22 caravan; 2.20 m on the car, that of Christchurch's B99 car, of its same dimensions, and on the service vehicle, the single unit truck/bus, the long rigid bus and the articulated bus, those of Auckland Transport's vehicles of their class. The A-double's dolly takes 1.25 m, that of its fifth wheel, like the other dollies. Whoever needs the legal maximum, 4.3 m, creates a custom vehicle in **Create vehicle**. The car's trailer is drawn as a caravan, with an A-frame drawbar inside the guide's rectangle, which is still its swept outline. Each articulation stops at the guide's 70°. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `au-austroads-automovil` | Passenger vehicle, 5.20 m | Passenger vehicle (5.2 m) |
| `au-austroads-automovil-remolque` | Passenger vehicle towing trailer, 17.60 m | Passenger vehicle towing trailer (17.6 m) |
| `au-austroads-vehiculo-servicio` | Service vehicle, 8.80 m | Service vehicle (8.8 m) |
| `au-austroads-camion-bus-rigido` | Single unit truck/bus, 12.50 m | Single unit truck/bus (12.5 m) |
| `au-austroads-bus-rigido-largo` | Long rigid bus, 14.50 m | Long rigid bus (14.5 m) |
| `au-austroads-bus-articulado` | Articulated bus, 19.00 m | Articulated bus (19 m) |
| `au-austroads-semirremolque` | Prime mover and semi-trailer, 19.00 m | Prime mover and semi-trailer (19 m) |
| `au-austroads-semirremolque-largo` | Prime mover and long semi-trailer, 25.00 m | Prime mover and long semi-trailer (25 m) |
| `au-austroads-bitren-25` | B-double, 25.00 m | B-double (25 m) |
| `au-austroads-bitren-26` | B-double, 26.00 m | B-double (26 m) |
| `au-austroads-tren-tipo-1` | A-double (Type I road train), 36.20 m | A-double (Type I road train) (36.2 m) |
| `au-austroads-tritren` | B-triple, 35.40 m | B-triple (35.4 m) |

And the four design vehicles of New Zealand, from Land Transport New Zealand's RTS 18, *New Zealand on-road tracking curves for heavy motor vehicles* (August 2007): those of its figures on pp. 6 to 10 and of its 17 sheets at 1:250. Its sheets trace the turns with the envelope of the body, and their radius is traced by the outer front corner: by the maintainer's decision (2026-12-21), each one steers the angle that puts that corner on the smallest radius of its sheets, 10 m on the medium rigid truck and 12.5 m on the other three, the turn the law requires of every vehicle. It is the turn of that sheet, not a steering lock, which the RTS 18 does not give. Where its sheets do not follow the printed dimension, the one that sweeps further inside is taken: the printed 7.10 m of the large rigid truck, and on the tour coach, about 7.2 m, as its sheets trace it, not its printed 6.70 m. The semitrailer is 17.90 m long, as its figure and its sheets give it (the text says 18 m), and predates the 19 m that New Zealand's 2016 rule allows; it has the 9.4 m from the kingpin to the equivalent rear axle with which its curves were drawn, which the RTS 18 says are valid only when driving forward. The tracks and the tires, which the RTS 18 does not dimension, are measured on the drawing of its sheets. The height of the large truck and the coach, which the RTS 18 does not give and for which no maker's sheet could be read, is the one Auckland Transport prints for vehicles of their class (maintainer's decision, 2026-12-21): 4.25 m and 3.89 m; the medium truck's is measured on its own drawing, which is higher: 3.76 m; the semitrailer's is New Zealand's legal maximum, 4.3 m, because the 4.371 m Auckland Transport prints for its semitrailer of the same lengths exceeds it. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `nz-rts18-camion-mediano` | Medium rigid truck, 8.00 m | Medium rigid truck |
| `nz-rts18-camion-grande` | Large rigid truck, 11.50 m | Large rigid truck |
| `nz-rts18-semirremolque` | Tractor-semitrailer, 17.90 m | Semi-trailer |
| `nz-rts18-bus-turismo` | Tour coach, 12.60 m | Tour coach |

And eighteen design vehicles of Sweden, from Trafikverket's VGU, *Vägars och gators utformning: Krav, Grundvärden* (publication 2024:148, version 2.0, December 2026): 17 of its 19 vehicles, with one of them, the Lbn, as two: a truck and a city bus. The VGU gives the turning radius and the swept width of each one, and the wheel angle it computes them with. The rigid ones steer the smaller of two angles: the standard's 42.5° and the one that puts the outer front corner of the body on the printed radius, which is what its swept widths give. The articulated ones steer 33°, the standard's angle for normal driving, so their real turn may be tighter: the VGU keeps 40° for analyzing the full turning ability. It is the angle of a short turn, like an intersection's: except for the 25.25 m modular train and the articulated bus, they cannot hold it in a longer one, in which their last units would close in toward the center. The heights are the ones it prints, except those of the minibus, the farm tractor's trailer and the lowboy trailer, measured on their figures. The snowplow carries its blade folded, 3.70 m wide, and is computed with that width along its whole length, as in the standard; the lowboy trailer runs empty. Two are left out: the motorcycle, for which the standard gives neither axles nor a turn, and the combine harvester towing its header, which steers with its rear wheels: Steerline takes rear-only steering on a vehicle with no trailer. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `se-vgu-automovil` | Passenger car, 4.90 m | Personbil P |
| `se-vgu-automovil-casa-rodante` | Passenger car and camper trailer, 13.30 m | Personbil med husvagn Ph |
| `se-vgu-minibus` | Minibus, 7.00 m | Minibuss Lbm |
| `se-vgu-camion-cisterna` | Tank truck or refuse collector, 9.40 m | Oljebil, sopbil Los |
| `se-vgu-camion-pesado` | Heavy truck, 12.00 m | Tunga lastbilar och normalbussar Lbn |
| `se-vgu-bus-urbano` | City bus, 12.00 m | Tunga lastbilar och normalbussar Lbn |
| `se-vgu-bus-largo` | Long bus, 13.00 m | Förlängd normalbuss Bf |
| `se-vgu-bus-3-ejes` | 3-axle bus, 15.00 m | Boggibuss Bb |
| `se-vgu-bus-3-ejes-direccional` | 3-axle bus with steered rear axle, 15.00 m | Boggibuss Bbsa |
| `se-vgu-bus-articulado` | Articulated bus, 18.00 m | Ledbuss Bl |
| `se-vgu-semirremolque` | Tractor-semitrailer, 16.00 m | Lastbil med påhängsvagn eller släpvagn Lps |
| `se-vgu-camion-forestal` | Logging truck with trailer, 24.00 m | Skogsbil Ls |
| `se-vgu-tractor-agricola` | Farm tractor with trailer, 13.30 m | Traktor med släp Ts |
| `se-vgu-tren-modular-25` | Modular truck with trailer, 25.25 m | Lastbil med släpvagn av modultyp Lmod |
| `se-vgu-tren-modular-34` | Modular AB-double, 34.50 m | Lastbil med släpvagn av modultyp Lmodf, förlängd |
| `se-vgu-cama-baja` | Tractor with lowboy trailer, 19.00 m | Specialfordon Lspec |
| `se-vgu-bomberos-escala` | Fire truck with ladder, 14.30 m | Utryckningsfordon Lu |
| `se-vgu-quitanieves` | Snowplow truck, 10.95 m | Driftfordon Ldrift |

And six design vehicles of Finland, all those of Väylävirasto's guide of intersections, *Tasoliittymien suunnittelu* (Väyläviraston ohjeita 6/2026, in force since February 1, 2026). The guide measures their turning radius at the center of the front axle, and each vehicle puts it there; of the two radii it gives, the smaller one is taken, that of the driving modes B to D. It is that of a short turn, like the one at an intersection: the three combinations cannot hold it in a longer one, where their last units would close in toward the center. The heavy ones are 4.4 m high, as the guide prints, the bus included; the car, 1.50 m, as the guide draws it, not the 1.35 m it prints. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `fi-vayla-automovil` | Passenger car, 5.00 m | Henkilöauto (Ha) |
| `fi-vayla-camion` | Truck, 8.00 m | Kuorma-auto (Ka) |
| `fi-vayla-bus` | Bus, 13.50 m | Linja-auto (La) |
| `fi-vayla-tren-modular` | Modular truck with trailer, 25.25 m | Moduulirekka (Kam) |
| `fi-vayla-camion-remolque` | Truck with trailer, 30.60 m | Perävaunullinen kuorma-auto (Kap) |
| `fi-vayla-semirremolque-remolque` | Tractor-semitrailer-trailer, 34.50 m | Perävaunullinen kuorma-auto (Kapp+p) |

And nine design vehicles of Poland, those of Tab. 5.4.1 of the intersection guidelines WR-D-31-1, *Wytyczne projektowania skrzyżowań drogowych. Część 1: Wymagania podstawowe* (Ministerstwo Infrastruktury, 2022). The table gives the length, the width and the radii of each one; the axles, the couplings and the tires are read on their plates. Each vehicle turns with the outer edge of the outer front wheel on its minimum outer radius. The height, which the guidelines do not give, is that of the tallest common vehicle of its class sold in Poland, from its maker's sheet: 1.94 m on the car, 3.50 m on the refuse collector, 4.00 m on the trucks, the semitrailer and the 2-axle and 3-axle buses, which is also the legal maximum, 2.98 m on the farm tractor, 3.25 m on its trailers and 3.40 m on the articulated bus. The farm tractor has five units, with the steered front axle of each trailer, and its trailers cannot hold the circle of its radius in a long turn. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `pl-wrd31-automovil` | Passenger car, 5.10 m | Pojazd osobowy |
| `pl-wrd31-camion-municipal` | Refuse collector, 9.90 m | Pojazd komunalny (np. śmieciarka) |
| `pl-wrd31-semirremolque` | Tractor-semitrailer, 16.50 m | Pojazd ciężarowy z naczepą |
| `pl-wrd31-camion` | Truck, 12.00 m | Pojazd ciężarowy bez przyczepy |
| `pl-wrd31-camion-remolque` | Truck with trailer, 18.75 m | Pojazd ciężarowy z przyczepą |
| `pl-wrd31-tractor-agricola` | Farm tractor with two trailers, 22.00 m | Ciągnik rolniczy z dwiema przyczepami |
| `pl-wrd31-bus-2-ejes` | 2-axle bus, 13.50 m | Autobus dwuosiowy |
| `pl-wrd31-bus-3-ejes` | 3-axle bus, 15.00 m | Autobus trzyosiowy |
| `pl-wrd31-bus-articulado` | Articulated bus, 18.75 m | Autobus przegubowy |

And six design vehicles of Norway, all those of Statens vegvesen's standard for streets and roads, *Veg- og gateutforming* (vegnormal N100:2026, in force since November 10, 2026). The standard gives the length, the width and the turning radius of each one, which the outer front corner of the body traces, and each vehicle puts it there; the axles and the couplings are those of its figures, and the tires, those of the DWG of its turning curves. The bus turns on the first of its two rear axles, as on its curve. On the modular B-double, the table and the curve disagree: the table, which is mandatory, governs, and the train sweeps 0.40 m less than its curve in the 180° turn. That radius is that of a short turn, like the one at an intersection: the train cannot hold it in a longer one, where its last unit would close in toward the center. The standard does not give the heights: the passenger car, which there is also a van, takes 1.99 m, and the bus, 4.00 m, those of the tallest short van and the tallest single-deck coach whose sheets could be read; the truck, the truck with trailer and the modular B-double, 4.50 m, those of the Norwegian standard for goods deliveries, and the small truck, 4.40 m, that of the 8 m truck of the Finnish guide. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `no-n100-automovil` | Passenger car, 4.80 m | Personbil, varebil og kombibil (P) |
| `no-n100-camion-pequeno` | Small truck, 8.00 m | Liten lastebil (LL) |
| `no-n100-camion` | Truck, 12.00 m | Lastebil (inkl. brannbil med stige) (L) |
| `no-n100-bus-3-ejes` | 3-axle bus, 15.00 m | Boggiebuss (B) |
| `no-n100-camion-remolque` | Truck with trailer, 22.00 m | Vogntog (VT) |
| `no-n100-tren-modular` | Modular B-double, 25.25 m | Modulvogntog (MVT) |

And six design vehicles of Taiwan, all those of the highway standard of its Ministry of Transportation and Communications (MOTC), 公路路線設計規範 (*Gonglu Luxian Sheji Guifan*, in force since July 28, 2026). Its Table 1.5.1 gives the length, the width, the height and the distances between axles of each one, and its figures, three radii of its turn. Each vehicle turns with the outer face of the outer front wheel on its minimum radius; on the WB12 the radius of the front corner governs, which asks for a barely smaller angle. The passenger car is 2.0 m high, and the others, 4.1 m, as the table gives. The standard does not give the width of the tires: one of 0.30 m is taken, with its outer face where the figures draw it. The double semitrailer WB18 has four units, with the dolly of the second one. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `tw-motc-automovil` | Passenger car, 5.50 m | 小客車 |
| `tw-motc-camion` | Truck, 9.00 m | 貨車 |
| `tw-motc-bus` | Bus, 12.20 m | 大客車 |
| `tw-motc-semirremolque-wb12` | Tractor-semitrailer WB12, 15.00 m | 中型半聯結車 |
| `tw-motc-semirremolque-wb15` | Tractor-semitrailer WB15, 16.50 m | 大型半聯結車 |
| `tw-motc-doble-semirremolque-wb18` | Double semitrailer WB18, 20.00 m | 全聯結車 |

And thirteen design vehicles of Denmark, all those of Vejdirektoratet's road standards (Vejregler), *Grundlag for udformning af trafikarealer* (September 2023, corrected in December 2025). The manual gives no turning radius, but the maximum angle of the front wheels, and each vehicle turns with it; the official plates of its curves confirm it. The 25 m bus and the motor home are not in its table of angles: the bus takes the 42° of the circle that its plate draws, and not the 42 gon (37.8°) that the plate labels, and the motor home, the smallest of the table. The 13.7 and 15 m buses turn on their drive axle, because the third one is self-steering, and the last axle of the 25 m one steers with the articulation, as on its plate. The special transport takes the dimensions of the plate of its curves. The trucks are 4.00 m high, the buses, 3.65 m, and the motor home, 3.30 m, as the manual gives; the passenger car, which there is also a van, takes 1.90 m, and the sweeper tractor, 2.29 m, those of vehicles sold there. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `dk-vr-tractor-barredor` | Sweeper tractor with trailer, 6.86 m | Traktor med anhænger og kost |
| `dk-vr-automovil` | Passenger car, 4.80 m | Person- og varebil |
| `dk-vr-bus-12` | Bus, 12.00 m | Bus med længden 12 m |
| `dk-vr-bus-13` | 3-axle bus, 13.70 m | Bus med længden 13,7 m |
| `dk-vr-bus-15` | 3-axle bus, 15.00 m | Bus med længden 15 m |
| `dk-vr-bus-biarticulado` | Bi-articulated bus, 25.00 m | Flerleddet bus med længde på 25 m |
| `dk-vr-casa-rodante` | Motor home, 7.50 m | Autocamper |
| `dk-vr-camion-recolector` | Refuse collector, 9.62 m | Renovationskøretøjer/lastbil 10 m |
| `dk-vr-camion` | Truck, 12.00 m | Lastbil med længden 12 m |
| `dk-vr-camion-remolque` | Truck with trailer, 18.75 m | Påhængsvogntog |
| `dk-vr-semirremolque` | Tractor-semitrailer, 16.50 m | Sættevogntog |
| `dk-vr-tren-modular` | Modular B-double, 25.18 m | Modulvogntog |
| `dk-vr-transporte-especial` | Tractor with special semitrailer, 22.00 m | Specialkøretøj |

And seven design vehicles of British Columbia, Canada, those that the *BC Supplement to TAC Geometric Design Guide* of its Ministry of Transportation and Infrastructure (April 2019) draws with their dimensions: two tractor-semitrailers, three long doubles and two logging trucks. The supplement gives the radius of the outer front wheel and, on the WB-24 and the three doubles, also that of the center of the front axle, which governs. These four have two, one to turn 90° and another, larger, to turn 180°, and at full lock they turn with the first: for a 180° turn, set the second one in **Steering**, which is 16.8 m on the WB-24, 14.9 m on the RMDs and 17.1 m on the TPD41. The logging trucks have a telescoping reach: the logs rest on two bunks, and under them runs the trailer, whose front axle on the LG3, and both on the LG5, always point to the hitch of the reach. The supplement refers the dimensions of two other vehicles, the I-BUS and the WB-20, to the national TAC guide, which is not free: they are not here. It does not give the heights either: the van semitrailers are 4.12 m high, the 13 feet 6 inches common there; the logs and the semitrailer of the WB-24, 4.15 m, the legal maximum of the province, as in its permit manual, and the tractors that pull semitrailers, 4.10 m. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `ca-bc-semirremolque-wb15` | Tractor-semitrailer WB-15, 19.55 m | WB-15 Tractor Semi-Trailer (W15) |
| `ca-bc-semirremolque-wb24` | Tractor-semitrailer WB-24, 34.70 m | WB-24 (W24) |
| `ca-bc-doble-rmd31` | Rocky Mountain double RMD31, 31.00 m | Rocky Mountain Double (RMD31) |
| `ca-bc-doble-rmd32` | Rocky Mountain double RMD32, 32.00 m | Rocky Mountain Double (RMD32) |
| `ca-bc-doble-tpd41` | Turnpike double TPD41, 40.97 m | Turnpike Double (TPD41) |
| `ca-bc-camion-maderero` | Logging truck with trailer LG3, 21.78 m | Tri-Axle Trailer Logging Truck (LG3) |
| `ca-bc-tracto-maderero` | Logging tractor with jeep dolly and pole trailer LG5, 22.67 m | Tractor Tandem Jeep / Pole Trailer (LG5) |

And eleven design vehicles of Hong Kong, those that the *Transport Planning and Design Manual* (TPDM) of its Transport Department (volume 2, chapter 2, August 2026) draws with their turn: two passenger cars, a light bus, two tour coaches, three double-decker buses, a delivery truck, a fire truck with platform and a container tractor-semitrailer. The manual gives three circles of each turn: that of the outer front wheel, an outer one and an inner one. Each vehicle turns with that wheel on its circle; on the Austin and the container vehicle that of the front corner governs, which asks for a somewhat smaller angle. Where the manual does not dimension the axles, they are read from the proportions of its drawings; those of the light bus are given by another of its tables, and those of the Daimler Fleetline, which it draws as a diagram, come from the three circles. The fire truck carries its boom ahead of the cab, and is 4.37 m high, the headroom the manual asks for it; the others are as high as its table gives. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `hk-tpdm-automovil` | Passenger car, 4.57 m | Private car |
| `hk-tpdm-automovil-grande` | Large passenger car, 5.49 m | Private car (large size) |
| `hk-tpdm-bus-ligero` | Light bus, 6.99 m | Public light bus |
| `hk-tpdm-bus-turismo-bedford` | Tour coach, 9.09 m | Tourist bus 35 seater Bedford |
| `hk-tpdm-bus-turismo-austin` | Tour coach, 9.15 m | Tourist bus Austin 950 FJ |
| `hk-tpdm-bus-fleetline` | Double-decker bus, 10.01 m | Bus Daimler Fleetline |
| `hk-tpdm-bus-metro` | Double-decker bus, 11.45 m | Metro bus |
| `hk-tpdm-bus-12` | Double-decker bus, 12.00 m | 12m bus |
| `hk-tpdm-camion-reparto` | Delivery truck, 7.63 m | Goods vehicle |
| `hk-tpdm-bomberos` | Fire truck with platform, 11.80 m | Larger fire appliance |
| `hk-tpdm-contenedor` | Container tractor-semitrailer, 16.00 m | Articulated container vehicle |

And nine design vehicles of Kenya, all those of the *Road Design Manual* (RDM 1.3) of its Ministry of Roads and Transport (2025), which says it adopts the harmonization of the countries of the East African Community: a 4×4, a bus, an articulated bus, a truck, three tractor-semitrailers, a truck with trailer and a double semitrailer (interlink). The table gives their dimensions and the radius of the outer front wheel. The row of the articulated bus does not add up to its length, and is completed with AASHTO's A-BUS, whose dimensions it repeats; the DV9, labeled as a truck with trailer, is a tractor-semitrailer, as in the draft East African standard. The kingpin of the DV5 tractor-semitrailer is read in the manual of Mozambique, which draws the same vehicle. The bus passes 0.30 m outside the inner radius of its figure in a steady turn, and 0.35 m in the 180° one, and the DV5 sweeps less than its own, which turns tighter than the table: 0.28 m in the 180° turn and 0.40 m in the 150° one. The 4×4 is 2.33 m high, like the Toyota Land Cruiser 78 with its roof rack, not the 1.3 m the table prints. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `ke-rdm-utilitario` | 4×4 utility vehicle DV1, 5.80 m | 4x4 utility |
| `ke-rdm-bus` | Bus DV2, 12.30 m | Single unit bus |
| `ke-rdm-bus-articulado` | Articulated bus DV3, 18.30 m | Articulated bus |
| `ke-rdm-camion` | Truck DV4, 11.00 m | Single unit truck |
| `ke-rdm-semirremolque-15` | Tractor-semitrailer DV5, 15.00 m | Truck + semi-trailer |
| `ke-rdm-semirremolque-18` | Tractor-semitrailer DV6, 18.50 m | Typical 5-axle truck |
| `ke-rdm-camion-remolque` | Truck with trailer DV7, 22.00 m | Rigid truck and drawbar trailer |
| `ke-rdm-interlink` | Interlink double semitrailer DV8, 22.00 m | Interlink (with a short truck tractor) |
| `ke-rdm-semirremolque-22` | Tractor-semitrailer DV9, 22.00 m | Rigid truck and drawbar trailer |

And seventeen reference vehicles of the Netherlands, those attributed to CROW, which publishes the ASVV, the recommendations for Dutch streets: a mobility scooter, a car, alone and with three trailers, an ambulance, a motor home, a truck, a tow truck, a fire truck, two buses, an articulated bus, a tractor-semitrailer, a truck with trailer, a combine harvester and a farm tractor with trailer. **Their dimensions come from a user's request, and twelve of the seventeen are not yet checked against the standard:** the stamp says so in the drawing. The other five were checked against the ASVV 2021: the car, the truck, the tractor-semitrailer, the 2-axle bus and the articulated one. The request gives the angle of the wheels, and no radius; the 5.80 m between the axles of the 2-axle bus, the length and the width of the ambulance, the turning circle of the mobility scooter, and the height of the scooter, the car, the truck and the fire truck are the ones CROW prints. Their sources, how the request was read and what is left to check are in the same document.

| Id | Vehicle | Class |
|---|---|---|
| `nl-crow-scooter-movilidad` | Mobility scooter, 1.32 m | Scootmobiel |
| `nl-crow-automovil` | Passenger car, 4.88 m | Personenauto |
| `nl-crow-ambulancia` | Ambulance, 6.27 m | Ambulance |
| `nl-crow-casa-rodante` | Motor home, 10.00 m | Camper |
| `nl-crow-camion` | Truck, 12.00 m | Vrachtauto |
| `nl-crow-cosechadora` | Combine harvester, 12.00 m | Landbouwvoertuig 2 |
| `nl-crow-camion-rescate` | Tow truck, 12.00 m | Bergingsvoertuig |
| `nl-crow-bomberos` | Fire truck, 12.00 m | Brandweerauto |
| `nl-crow-bus-2-ejes` | 2-axle bus, 12.02 m | Autobus 1 |
| `nl-crow-bus-3-ejes` | 3-axle bus, 15.00 m | Autobus 2 |
| `nl-crow-automovil-caballos` | Passenger car and horse trailer, 8.38 m | Personenauto + Paardentrailer |
| `nl-crow-automovil-remolque` | Passenger car and box trailer, 10.88 m | Personenauto + Aanhanger |
| `nl-crow-automovil-bote` | Passenger car and boat trailer, 12.88 m | Personenauto + Boottrailer |
| `nl-crow-semirremolque` | Tractor-semitrailer, 16.50 m | Trekker Oplegger |
| `nl-crow-tractor-agricola` | Farm tractor with trailer, 18.00 m | Landbouwvoertuig 1 |
| `nl-crow-bus-articulado` | Articulated bus, 18.75 m | Gelede Bus |
| `nl-crow-camion-remolque` | Truck with trailer, 19.25 m | Vrachtauto + Aanhanger |

And sixteen design vehicles of Indonesia, those of the *Pedoman Desain Geometrik Jalan* (PDGJ) of Bina Marga, its directorate of highways (Pedoman No. 13/P/BM/2021): a passenger car, two minibuses, five buses, four trucks, two fire trucks and two tractor-semitrailers. The table gives their dimensions and the radius of the center of the front axle, and each vehicle puts it there; from it also come the inner radii of the 180° turn and the wheel angles that the templates print. The height of the trucks and of the 6.17 m minibus is that of one with its body, because the table prints that of the chassis with its cab. The two fire trucks, for which the table prints none, take that of the trucks, and the two combinations, the legal maximum, 4.20 m. One of the seventeen is left out, the 16.80 m truck with trailer, whose dimensions do not agree. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `id-pdgj-automovil` | Passenger car, 4.19 m | Toyota Avanza |
| `id-pdgj-minibus-5` | Minibus, 5.38 m | Toyota Hiace |
| `id-pdgj-minibus-6` | Minibus, 6.17 m | Isuzu ELF NLR 55 BLX |
| `id-pdgj-bomberos-2-ejes` | Fire truck, 7.73 m | Truk Pemadam Kebakaran 2 |
| `id-pdgj-bus-urbano-7` | City bus, 7.30 m | Bus Angkutan Masal Sedang |
| `id-pdgj-bus-7` | Bus, 7.26 m | Bus Mitsubishi Kecil |
| `id-pdgj-bus-8` | Bus, 7.68 m | Bus Sedang Mitsubishi FE84GBC(4x2) |
| `id-pdgj-camion-9` | 2-axle truck, 8.85 m | Truk Hino 500 Cargo FG 260 JM (T1.2) |
| `id-pdgj-camion-8` | 2-axle truck, 7.60 m | Truk Isuzu Giga FVR 34 S 245 PS (T1.2) |
| `id-pdgj-bomberos-3-ejes` | Fire truck, 9.93 m | Truk Pemadam Kebakaran 1 |
| `id-pdgj-bus-urbano-12` | City bus, 11.95 m | Bus angkutan massal ukuran besar |
| `id-pdgj-camion-3-ejes` | 3-axle truck, 11.95 m | Truk Hino 500 Cargo FL 245 JW (T1.22) |
| `id-pdgj-camion-12` | 2-axle truck, 11.95 m | Truk Isuzu Giga FVR 34 U (T1.2) |
| `id-pdgj-bus-12` | Bus, 12.10 m | Bus Besar |
| `id-pdgj-semirremolque-4-ejes` | 4-axle tractor-semitrailer, 16.20 m | Truk Gandengan Hino 4 sumbu (T1.2+2.2) |
| `id-pdgj-semirremolque-6-ejes` | 6-axle tractor-semitrailer, 16.40 m | Truk Tempelan Hino 6 sumbu (T1.22+222) |

And six design vehicles of Ireland, those of the junction standard of Transport Infrastructure Ireland, *Geometric Design of Junctions* (DN-GEO-03060, May 2023, Appendix A): a passenger car, a bus, an articulated bus, a truck, a tractor-semitrailer and a truck with trailer. A sheet gives the dimensions, the track, the lock-to-lock time and the turning radius of each one. The radius is curb-to-curb, where the vehicle puts the outer face of the outer front wheel, or, on the bus and the truck, wall-to-wall, where it puts the front corner of the body. That of the tractor-semitrailer is that of a short turn, like the one at an intersection: it cannot hold it in a longer one, where the semitrailer would close in toward the center. The printed track leaves the wheels inside the sides of the body on four of them, by up to 0.10 m on the bus. The passenger car and the two buses do not take the printed height, lower than that of real vehicles of their class: the car is 1.94 m high, like the Toyota Land Cruiser, and each bus, 3.40 m, like a real electric one. The 15 m coach is left out, because the standard does not say which axles steer. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `ie-dngeo-automovil` | Passenger car, 4.22 m | DB32 Private Car |
| `ie-dngeo-bus` | Bus, 12.00 m | 'Standard' Rigid Bus |
| `ie-dngeo-bus-articulado` | Articulated bus, 17.87 m | Bendi-Bus |
| `ie-dngeo-camion` | Truck, 11.00 m | 11m (Large) Rigid Truck (12.5m min. radius) |
| `ie-dngeo-semirremolque` | Tractor-semitrailer, 16.48 m | FTA Design Articulated Vehicle (1998) |
| `ie-dngeo-camion-remolque` | Truck with trailer, 18.75 m | FTA Design Drawbar Vehicle (1998) |

And eleven design vehicles of Latvia, those of the recommendations for at-grade intersections of Latvijas Valsts ceļi (LVC), the state company that manages its roads (*Ieteikumi ceļu projektēšanai. Vienlīmeņa ceļu mezgli*, 2025): a passenger car, a van, two trucks, a refuse collector, three buses, an articulated bus, a tractor-semitrailer and a truck with trailer. The table gives their dimensions and the outer turning radius, that of the front corner of the body, and each vehicle puts its corner there. From that same angle come the other two figures of their plates, the radius of the outer front wheel and how far the tail swings out, to within 1.5 cm. The wheelbase of the tractor is that of its plate, 3.95 m, because with the 2.95 m of the table it does not add up to its length. The recommendations give no side friction table. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `lv-lvc-automovil` | Passenger car, 4.88 m | Vieglais pasažieru transportlīdzeklis (L=4.88m) |
| `lv-lvc-furgon` | Van, 6.84 m | Kravas transportlīdzeklis < 3,5 t (L=6.84m) |
| `lv-lvc-camion-2-ejes` | 2-axle truck, 9.22 m | Kravas transportlīdzeklis > 3,5 t (2-asu, L=9.22m) |
| `lv-lvc-camion-3-ejes` | 3-axle truck, 9.70 m | Kravas transportlīdzeklis > 3,5 t (3-asu, L=9.70m) |
| `lv-lvc-camion-recolector` | Refuse collector, 9.90 m | Atkritumu izvešanas transportlīdzeklis (3-asu, L=9.90m) |
| `lv-lvc-bus-12` | 2-axle bus, 12.00 m | Autobuss (2-asu, L=12.00m) |
| `lv-lvc-bus-13` | 3-axle bus, 13.70 m | Autobuss (3-asu, L=13.70m) |
| `lv-lvc-bus-15` | 3-axle bus, 14.95 m | Autobuss (3-asu, L=15.00m) |
| `lv-lvc-bus-articulado` | Articulated bus, 18.00 m | Autobuss (Posmainais, L=18.00m) |
| `lv-lvc-semirremolque` | Tractor-semitrailer, 16.50 m | Vilcējs ar puspiekabi (L=16.50m) |
| `lv-lvc-camion-remolque` | Truck with trailer, 18.75 m | Kravas transportlīdzeklis ar piekabi (L=18.75m) |

And nine design vehicles of Israel, those of the guidelines for urban streets of its Ministries of Construction and Housing and of Transport (*Hanchayot le-tichnun rechovot be-arim*, 2nd edition, October 2020): a passenger car, a service vehicle, a truck, a city bus, two articulated buses, two tractor-semitrailers and a truck with trailer. The table gives their dimensions and the outer turning radius, traced by the front corner of the body, and each vehicle puts its corner there. The truck with trailer sweeps 0.36 m less than its figure prints: the figure labels that radius and draws a tighter turn. Those of the three buses and of the service vehicle, on the other hand, draw a wider turn than the one they label: from side to side, the bus's 180° turn takes 1.30 m less room here than the one drawn. The standard gives no heights, only the legal maximum of trucks and buses, 4.00 m: they come from its own drawings, from other guidelines of the Ministry of Transport and from the sheets of an Israeli bodybuilder. The two tractor-semitrailers are 4.30 m high, like one with a high container. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `il-hanchayot-automovil` | Passenger car P, 5.00 m | פרטי ומסחרי קל (P) |
| `il-hanchayot-vehiculo-servicio` | Service vehicle SV, 9.50 m | רכב שירות (SV) |
| `il-hanchayot-camion` | Truck SU, 9.00 m | משאית עירונית (SU) |
| `il-hanchayot-bus` | City bus BUS, 12.00 m | אוטובוס (BUS) |
| `il-hanchayot-bus-articulado` | Articulated bus A-BUS, 17.95 m | אוטובוס מפרקי רגיל (A-BUS) |
| `il-hanchayot-bus-articulado-largo` | Articulated bus BRT, 18.75 m | אוטובוס מפרקי ארוך (כולל תאו״מ – BRT) |
| `il-hanchayot-semirremolque-wb12` | Tractor-semitrailer WB-12, 14.10 m | רכב משא מורכב (WB-12) |
| `il-hanchayot-semirremolque-wb15` | Tractor-semitrailer WB-15, 17.60 m | רכב משא מורכב ארוך (WB-15) |
| `il-hanchayot-camion-remolque` | Truck with trailer WB-15, 18.75 m | רכב משא מחובר (WB-15) |

And five design vehicles of South Africa, those of the *Guidelines for Human Settlement Planning and Design*, the "Red Book" (volume 2, chapter 7, 2000): a passenger car, a truck, a bus, a truck with trailer and a tractor-semitrailer. A guide of 2019 replaced that edition, but it gives no vehicle dimensions: that is why the names carry the year. The table gives their dimensions and their minimum radius, which is put at the outer front wheel, the reading that turns widest. The hitch of the truck with trailer is an assumption. That combination sweeps less than in the wheel tracks of a guide of 1986, which takes the truck and the drawbar as one rigid piece: 0.63 to 2.10 m less in a long turn and, in a 90° turn, like the one at an intersection, with a curb radius of 10 m, 2.32 m less at its tightest point and 2.81 m on entering it. In that same turn, the tractor-semitrailer sweeps 0.43 m less than in them, and the truck, 0.06 m, because the turn ends before they have fully cut in. The "Red Book" only gives the heights it uses for sight distance, 1.3 and 2.6 m: the car is 2.00 m high, as on a drawing of the Johannesburg Roads Agency; the bus, 3.90 m, like a coach sold there; and the truck and the combinations, 4.30 m, the legal maximum. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `za-redbook-automovil` | Passenger car, 4.80 m | Passenger car (P) |
| `za-redbook-camion` | Truck, 9.10 m | Single unit (SU) |
| `za-redbook-bus` | Bus, 12.30 m | Single unit bus (BUS) |
| `za-redbook-camion-remolque` | Truck with trailer, 19.20 m | Single unit + trailer (SU+T) |
| `za-redbook-semirremolque` | Tractor-semitrailer WB-15, 17.00 m | Semi-trailer (WB-15) |

And four design vehicles of Czechia, those of the *Metodika pro rozšíření jízdních pruhů ve směrových obloucích a aplikaci vlečných křivek vozidel* (Brno, 2015), published by its Ministry of Transport: a passenger car, a truck, a tractor-semitrailer and a 3-axle bus. The dimensions of its table are those of TP 171, the Czech technical conditions for turning paths, which could not be read and whose revision is announced. The table also gives the outer turning radius of each one, that of its outline, which the front corner of the body follows, and each vehicle puts its corner there. The document also has tables of swept widths for the truck, the tractor-semitrailer and the bus, and with the angle that follows from that radius the model gives the smallest radius of each table, to less than 1 cm, and its widths at 90°, to 7 cm or less at the radii where that turn becomes steady. The bus turns on the center of its two rear axles, as its table asks for, and not on the first one, as a coach that steers its third axle does: this way it sweeps more on the inside, but its tail swings out up to 0.26 m less than it would there. The columns of that table from a 40 m radius on are not used, because they are those of no vehicle. The passenger car and the bus do not take the printed height, lower than that of real vehicles of their class: the car is 1.66 m high, like the Škoda Kodiaq, and the bus, 3.77 m, like the Setra S 519 HD. The document gives no side friction table. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `cz-metodika-automovil` | Passenger car O1, 4.74 m | Osobní automobil |
| `cz-metodika-camion` | Truck N2, 10.10 m | Velký nákladní automobil |
| `cz-metodika-semirremolque` | Tractor-semitrailer NS, 16.50 m | Návěsová souprava |
| `cz-metodika-bus-3-ejes` | 3-axle bus BUS15, 14.95 m | Dálkový a linkový autobus |

And eight design vehicles of Slovakia: the 16.50 m tractor-semitrailer of the TP 73 6102 (*Projektovanie ciest*, 2024), the design vehicle of its intersections, and the seven of the swept-path study published by its road administration, the Slovenská správa ciest (RÚ 3/2012): a passenger car, a van, two trucks, two buses, one of them articulated, and a truck with trailer. The study's templates give the radius that the outer front corner of the body traces, printed on five vehicles and read to scale on the three-axle truck and on the truck with trailer, and each one puts that corner on it; that of the tractor-semitrailer, at the center of the front axle, is read on the figure of its standard. The car, the van, the two-axle truck and the buses take a height greater than the printed one, which is that of a low sedan, a low-roof van, a cab without its box and a bus without air conditioning. The Slovak standards make side friction depend on the superelevation too, so there is no table. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `sk-ssc-automovil` | Passenger car M1, 4.57 m | kategória M1 |
| `sk-ssc-furgon` | Van N1, 5.51 m | kategória N1 |
| `sk-ssc-camion-2-ejes` | Truck N2, 8.68 m | kategória N2 |
| `sk-ssc-camion-3-ejes` | Truck N3, 9.80 m | kategória N3 |
| `sk-ssc-bus` | Bus M3, 11.79 m | kategória M3 |
| `sk-ssc-bus-articulado` | Articulated bus M3, 18.75 m | kategória M3 – kĺbový autobus |
| `sk-ssc-camion-remolque` | Truck with trailer N3, 18.75 m | kategória N3 prívesová súprava |
| `sk-ssc-semirremolque` | Tractor-semitrailer, 16.50 m | Vozidlá s max. dĺžkou 16,5 m - súpravy ťahača s návesom, autobusy s 2, 3 a viac nápravami |

And nine design vehicles of Iceland, all those of the *Veghönnunarreglur*, the road design rules of Vegagerðin, its road and coastal administration (part 01, edition of August 1, 2010): a passenger car, a small truck, a truck, a 3-axle bus, an articulated bus, two tractor-semitrailers and two trucks with trailer. The rules draw the dimensions and the turn of each one, with the radius of the outer front wheel or, on the passenger car, that of the corner of the body, and each vehicle puts it there. Their setup guide also gives the angle of the wheels at full lock, always larger than that of this radius, and the smaller one governs: with it, six of them pass up to 0.30 m outside the printed inner radius. The articulated bus keeps the standard's dimensions, and sweeps 0.42 m more than its plate, which draws another bus. The truck and the combinations are 4.50 m high, the maximum the standard gives, although the legal one is 4.20 m. The small truck takes that legal maximum, because the Finnish intersection guide gives 4.4 m to one of its size; the height of the passenger car and that of the 3-axle bus come from vehicles sold or run there, and that of the articulated bus, from the Danish manual. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `is-vhr-automovil` | Passenger car, 4.80 m | Fólksbifreið, FB |
| `is-vhr-camion-pequeno` | Small truck, 8.00 m | Lítil vöru- og flutningabifreið, LVB |
| `is-vhr-camion` | Truck, 12.00 m | Vöru- og flutningabifreið, VB |
| `is-vhr-bus-3-ejes` | 3-axle bus, 15.00 m | Hópbifreið, HB |
| `is-vhr-bus-articulado` | Articulated bus, 18.00 m | Liðvagn, LV |
| `is-vhr-semirremolque-16` | Tractor-semitrailer, 16.50 m | Ökutæki með festivagni, ÖF |
| `is-vhr-semirremolque-18` | Tractor-semitrailer, 18.75 m | Ökutæki með festivagni, undantekning, ÖFU |
| `is-vhr-camion-remolque-22` | Truck with trailer, 22.00 m | Ökutæki með tengivagni, ÖT |
| `is-vhr-camion-remolque-25` | Truck with trailer, 25.25 m | Ökutæki með tengivagni, undantekning, ÖTU |

And seven design vehicles of Ghana, those of the *Ghana Road Design Guide 2023* (RDG) of its Ministry of Roads and Highways: a passenger car, a van, two trucks, a bus and two tractor-semitrailers. The table gives their dimensions and heights, and the figures, four radii of a single turn: each vehicle puts the center of its front axle on the radius that its figure gives there, the one that best reproduces the other three. In the 180° turn, two of them sweep considerably less on the inside than their figures: the 16.50 m tractor-semitrailer, by 0.97 m, and by 0.3 to 0.5 m in the shorter turns, because the figure does not follow the dimensions of the table, and the 12.10 m truck, by 0.62 m, because its figure prints the radii of an AASHTO truck with a longer wheelbase. The radius of the 21.00 m tractor-semitrailer is that of a short turn, like the one at an intersection: it cannot hold it in a longer one, where the semitrailer would close in toward the center. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `gh-rdg-automovil` | Passenger car S-5, 4.70 m | Small Vehicle (Saloon/Sedan) |
| `gh-rdg-furgon` | Van M-6, 6.00 m | Medium Vehicle (SUV, van, pick-up) |
| `gh-rdg-camion-9` | Truck L-9, 9.10 m | Large Vehicle Type 1 (Medium bus, light/medium truck) |
| `gh-rdg-camion-12` | Truck L-12, 12.10 m | Large Vehicle Type 2 (Heavy truck/ large Bus) |
| `gh-rdg-bus-12` | Bus L-12, 12.10 m | Large Vehicle Type 2 (Heavy truck/ large Bus) |
| `gh-rdg-semirremolque-17` | Tractor-semitrailer T-17, 16.50 m | Trailer Type 1 (Light semi-trailer truck) |
| `gh-rdg-semirremolque-21` | Tractor-semitrailer T-21, 21.00 m | Trailer Type 2 (Heavy semi-trailer truck) |

And four design vehicles of Honduras, those of the *Manual de Carreteras* of its Secretaría de Obras Públicas, Transporte y Vivienda (SOPTRAVI), volume 3, *Instrucciones de Diseño* (December 1996): a passenger car, a bus and two tractor-semitrailers, with four and five axles. A plate gives the dimensions of each one and three radii of its turn, without saying where it measures them: the turning radius is read at the outer front wheel; the largest one, at the front corner, and the smallest one, at the inner side. Each vehicle takes the smaller of the angles that the first two ask for: that of the corner on the passenger car and the T3-S2, and that of the wheel on the bus and the T2-S2. With it, the inner side of the car passes 0.22 m outside that of its plate, and that of the bus, 0.17 m, because those three radii do not come from one angle. The T2-S2 sweeps more than its own plate, which draws a shorter tractor than the one it labels. The manual gives no heights: the car is 1.94 m high, like the 250 series Toyota Prado sold there; the bus, 3.74 m, like an Irizar i6S coach, and the two combinations, 4.12 m, like the common dry vans of North America. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `hn-soptravi-automovil` | Passenger car Ap, 5.80 m | vehículo tipo Ap |
| `hn-soptravi-bus` | Bus B, 9.10 m | vehículo tipo B (Bus) |
| `hn-soptravi-semirremolque-t2-s2` | Tractor-semitrailer T2-S2, 16.00 m | vehículo tipo T2-S2 |
| `hn-soptravi-semirremolque-t3-s2` | Tractor-semitrailer T3-S2, 17.90 m | vehículo tipo T3-S2 |

And three design vehicles of Croatia, those of the guide on roundabouts of Hrvatske ceste (HC), the company that manages its state roads (*Smjernice za projektiranje kružnih raskrižja na državnim cestama*, 2014, Dodatak D): a tractor-semitrailer, a truck with center-axle trailer and a truck with a trailer whose front axle is steered by its drawbar. All three turn with the front corner of the body on the circle of 12.50 m radius that the guide gives. The semitrailer turns on its last axle, because only then, with the other dimensions of its figure, does it sweep the widths that the guide tabulates for it; the guide does not say so, and it is deduced from those widths. On the middle axle, the one its figure dimensions, it would sweep 2.19 m less on that circle, and its tail would swing out 0.18 m more at the start of the turn. The guide gives neither the width nor the height: they take 2.60 m, which those widths ask for, and 4.00 m, that of the trailers sold in the country. The side friction of the Croatian road design regulation depends on the superelevation too, and is not added. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `hr-hc-semirremolque` | Tractor-semitrailer, 16.50 m | Mjerodavno vozilo s poluprikolicom |
| `hr-hc-camion-remolque-ejes-centrales` | Truck with center-axle trailer, 18.75 m | Vučno vozilo s poluprikolicom |
| `hr-hc-camion-remolque` | Truck with trailer, 18.75 m | vučno vozilo s prikolicom |

And five design vehicles of Armenia, those of its construction norms for roads, by its Urban Development Committee (*Avtomobilayin chanaparhner*, HHShN 32-01-2022, consolidated text of 2025): a passenger car, a 3-axle bus, a truck, a tractor-semitrailer and a truck with trailer. Their tables and drawings give the dimensions and the minimum turning radius, that of the path of the front wheel, and each vehicle puts the outer face of its outer front wheel there. The bus turns on the second of its axles, because its figure draws the third one steered. The truck sweeps 0.32 m less than its figure, and on the inner side it passes up to 0.34 m farther from the center: the plan of that figure does not follow the dimensions of the norms, which govern. The truck with trailer sweeps 0.42 m more than its own: the norms do not dimension its coupling, which goes under the truck's box, as in its side view. The norms give no heights: they are those of real vehicles, from their makers' sheets, and none exceeds the legal maximum, 4.00 m. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `am-hhshn-automovil` | Passenger car, 4.90 m | Մարդատար ավտոմեքենա |
| `am-hhshn-bus` | 3-axle bus, 15.00 m | Ավտոբուս |
| `am-hhshn-camion` | Truck, 12.00 m | Բեռնատար ավտոմեքենա |
| `am-hhshn-semirremolque` | Tractor-semitrailer, 16.50 m | Ավտոգնացք, բաղկացած թամբային քարշակից և կիսակցորդից |
| `am-hhshn-camion-remolque` | Truck with trailer, 19.80 m | Ավտոգնացք, բաղկացած բեռնատարից և կցորդից |

And four design vehicles of Mozambique, those of the *Manual de Dimensionamento Geométrico* of its Administração Nacional de Estradas (ANE, 2019): a 4×4, a truck, a bus and a tractor-semitrailer. The table gives their dimensions and the radius of the outer front wheel, and each vehicle puts its wheel there. The rows of the bus and of the tractor-semitrailer do not add up to their lengths: they are completed with the dimensions of their figures, and the position of the kingpin is also read on that of the latter. The inner side of the bus passes 0.30 m outside the radius that its figure prints in a steady turn, and 0.35 m in the 180° one, like that of Kenya's bus, and the tractor-semitrailer sweeps less than its own figure, which turns tighter than the table: 0.28 m in the 180° turn and 0.40 m in the 150° one. The 4×4 is 2.33 m high, like the Toyota Land Cruiser 78 with its roof rack, and not the 1.3 m that the table prints. The other two, the DV5 and the DV6, are left out, because the table does not say how their wheelbase is split. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `mz-ane-utilitario` | 4×4 utility vehicle DV1, 5.80 m | Utilitário 4x4 |
| `mz-ane-camion` | Truck DV2, 11.00 m | Camião simples |
| `mz-ane-bus` | Bus DV3, 12.10 m | autocarro simples |
| `mz-ane-semirremolque` | Tractor-semitrailer DV4, 15.00 m | camião + semi-reboque |

And six design vehicles of Ukraine, those of its standard for at-grade intersections (ГБН В.2.3-37641918-555:2016, HBN V.2.3-555, reissued in 2022): a passenger car, a truck, two buses and two trucks with trailer. The standard gives their dimensions, two turning radii and the width that they sweep with each one in four turns. It defines the radius at the inner edge of the swept path, and the car and the truck put it there. The other four put it at the center of the front axle, because with that definition they would sweep, in the largest turn, 1.0 to 2.5 m less than its own table prints. With those two readings the widths come out within 0.41 m of the printed ones, except for one that looks like a misprint. In 12 of the other 47, the model sweeps less than the table: up to 0.34 m on the truck, in the largest turn, and up to 0.32 m on the buses, in one of the intermediate ones. The standard gives no heights: 1.99 m for the car, 3.87 m for the 2-axle bus and 4.00 m for the others, the legal maximum. It has no side friction table either. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `ua-hbn-automovil` | Passenger car, 5.79 m | Легковий автомобіль |
| `ua-hbn-camion` | Truck, 9.15 m | Вантажний автомобіль |
| `ua-hbn-bus-2-ejes` | 2-axle bus, 13.00 m | Автобус міжміський, міський (односкладний) |
| `ua-hbn-bus-3-ejes` | 3-axle bus, 14.50 m | Автобус далекого прямування |
| `ua-hbn-camion-remolque-22` | Truck with trailer, 22.00 m | Автопоїзд середній (з напівпричепом) |
| `ua-hbn-camion-remolque-25` | Truck with trailer, 25.25 m | Автопоїзд важкий (з причепом) |

And five design vehicles of California, United States, those of the *Highway Design Manual* (HDM) of Caltrans, the state's department of transportation (7th edition, chapter 400, September 2023): two tractor-semitrailers, a 40-foot bus, a 45-foot one, which also stands for motor homes, and a 60-foot articulated bus. The STAA tractor-semitrailer is the one the manual asks for on the national truck network and on the other state routes. The CA Legal one, shorter, is for where the first is not feasible, and for the roundabouts of the routes that do not allow STAA trucks. The manual measures the turning radius at the outer front wheel where the curve begins, with the vehicle still straight, and each vehicle puts its wheel there; at full lock, the wheel runs 0.12 to 0.34 m further inside, as on the manual's templates, which the model repeats within 3.5 cm. The two tractor-semitrailers have another template, a wider one, for places where they do not have to stop before turning: to trace it, set in **Steering** a radius of 19.13 m on the STAA one and of 16.99 m on the CA Legal one. The manual also gives the largest angle between the two units, 70° on the tractor-semitrailers and 50° on the articulated bus. It gives no heights: they are those of vehicles sold or used in California. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `us-ca-hdm-semirremolque-staa` | Tractor-semitrailer STAA, 21.95 m | STAA Design Vehicle |
| `us-ca-hdm-semirremolque-legal` | Tractor-semitrailer CA Legal, 19.81 m | California Legal Design Vehicle |
| `us-ca-hdm-bus-12` | Bus, 12.19 m | 40-Foot Bus Design Vehicle |
| `us-ca-hdm-bus-14` | Bus or motor home, 13.72 m | 45-Foot Bus & Motorhome Design Vehicle |
| `us-ca-hdm-bus-articulado` | Articulated bus, 18.29 m | 60-Foot Articulated Bus Design Vehicle |

And fifteen design vehicles of Alberta, Canada, those of the *Highway Geometric Design Guide* (HGDG) of Alberta Infrastructure (chapter D, August 1999): a passenger car, alone and with a camper trailer, a truck, three buses, one of them articulated, four tractor-semitrailers, a B-train, two long doubles, a triple and a logging tractor with a jeep dolly and a pole trailer. The guide gives the minimum radius of the outer front wheel, and each vehicle puts that wheel there at full lock. For the heavy ones it also gives a medium radius, the one it designs intersections with, and for the combinations a maximum one: the table in their sources says which radius to set in **Steering** to use them. With that wheel on the line of its templates, the models sweep what they draw or somewhat more, except two: the truck, whose smallest template is drawn tighter than its label says, and the logging tractor, whose template joins several configurations and offtracks up to 3.58 m more: for it, use the guide's template as well. The passenger car does not take the printed height, 1.30 m, but the 1.99 m of a Toyota Tundra pickup, because the class includes those pickups. The car with a boat trailer and the recreational double, for which the guide only gives the radius, are left out. For side friction, choose **BC MoTI 2019 (Canada)**: the guide gives the same values. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `ca-ab-hgdg-automovil` | Passenger car P, 5.80 m | Passenger Car |
| `ca-ab-hgdg-automovil-casa-rodante` | Car and camper trailer Pt, 14.90 m | Travel Trailer |
| `ca-ab-hgdg-camion` | 2-axle truck SU9, 9.10 m | Single Unit Truck |
| `ca-ab-hgdg-bus-urbano` | City bus BUS, 12.10 m | City Bus |
| `ca-ab-hgdg-bus-articulado` | Articulated bus A-BUS, 18.40 m | Articulated Bus |
| `ca-ab-hgdg-bus-interurbano` | Intercity bus I-BUS, 12.20 m | Intercity Bus |
| `ca-ab-hgdg-semirremolque-wb12` | Tractor-semitrailer WB-12, 15.20 m | Semi-Trailer Combination |
| `ca-ab-hgdg-semirremolque-wb15` | Tractor-semitrailer WB-15, 16.70 m | Semi-Trailer Combination |
| `ca-ab-hgdg-semirremolque-wb17` | Tractor-semitrailer WB-17, 19.50 m | Semi-Trailer Combination |
| `ca-ab-hgdg-semirremolque-wb21` | Tractor-semitrailer WB-21, 25.00 m | Semi-Trailer Comb. |
| `ca-ab-hgdg-bitren-wb23` | B-train WB-23, 25.00 m | Double Trailer Comb. |
| `ca-ab-hgdg-doble-wb28` | Rocky Mountain double WB-28, 31.00 m | Rocky Mountain Double |
| `ca-ab-hgdg-triple-wb33` | Triple semitrailer WB-33, 35.00 m | Triple Trailer Comb. |
| `ca-ab-hgdg-doble-wb36` | Turnpike double WB-36, 38.00 m | Turnpike Double |
| `ca-ab-hgdg-tracto-maderero` | Logging tractor with jeep dolly and pole trailer LOG, 30.50 m | Log Haul Truck |

And five design vehicles of Ontario, Canada, those of its Ministry of Transportation (MTO): an intercity bus, three tractor-semitrailers and a 40 m double. The dimensions come from the *MTO Design Supplement for TAC Geometric Design Guide* (November 2026) and from its guide on long combination vehicles (*Long Combination Vehicles, Best Practices for Design*, September 2021). The 1994 manual that the supplement replaced completes what they do not give: the dimensions of the bus, the width of the three tractor-semitrailers and the radius of two of them. The bus, the WB-15 and the WB-17.5 put the outer front wheel on their radius; the double, the center of the front axle, and the WB-20.5 turns at the angle that the guide gives, 29.2°. The three tractor-semitrailers sweep 0.26 to 0.56 m less on the inside than the 1994 turning templates, read to scale, because the printed dimensions, radii and angle govern. The documents give no heights: the vans are 4.12 m high, as is usual there, the tractors, 4.10 m, and the bus, 3.72 m, like a single-deck coach. The two in force give no side friction table either: in the province, choose **BC MoTI 2019 (Canada)**, which gives the supplement's minimum radii to within 7 m. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `ca-on-mto-bus` | Intercity bus B-12, 12.20 m | Single Unit Inter-City Bus |
| `ca-on-mto-semirremolque-wb15` | Tractor-semitrailer WB-15, 16.80 m | WB-15 Tractor-Semitrailer |
| `ca-on-mto-semirremolque-wb175` | Tractor-semitrailer WB-17.5, 19.50 m | WB-17.5 Tractor-Semitrailer |
| `ca-on-mto-semirremolque-wb205` | Tractor-semitrailer WB-20.5, 22.30 m | WB-20.5 Tractor-Semitrailer |
| `ca-on-mto-doble-lcv` | Turnpike double LCV, 40.00 m | LCV A-TRAIN |

And five design vehicles of Tanzania, those of the *Road Geometric Design Manual* (RGDM) of its Ministry of Works (2011 edition): a passenger car, a truck, a bus, a truck with trailer and a tractor-semitrailer. One table gives the wheelbases, the overhangs and the width, and another, the minimum turning radius, which is put at the outer front wheel, where the templates of the manual measure theirs. The truck with trailer has no radius of its own: it takes that of the articulated vehicles, among which the manual draws it, and its hitch is an assumption. It sweeps less than its template, which takes the truck and the drawbar as one rigid piece: 0.63 to 1.52 m less in a long turn and, in a 90° turn, like the one at an intersection, with a curb radius of 15 m, 1.61 m less at its tightest point and 2.10 m on entering it. The radius of the tractor-semitrailer is that of a short turn, like the one at an intersection: it cannot hold it in a longer one, where the semitrailer would close in toward the center. The manual only gives the heights it uses for sight distance, 1.3 and 2.6 m: the car is 2.12 m high, like the Toyota Land Cruiser 78; the bus, 4.00 m, like a coach offered there; and the others, 4.30 m. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `tz-rgdm-automovil` | Passenger car, 4.80 m | Passenger car (P) |
| `tz-rgdm-camion` | Truck, 9.10 m | Single unit (SU) |
| `tz-rgdm-bus` | Bus, 12.30 m | Single unit bus (BUS) |
| `tz-rgdm-camion-remolque` | Truck with trailer, 19.20 m | Single unit + trailer (SU + T) |
| `tz-rgdm-semirremolque` | Tractor-semitrailer WB-15, 17.40 m | Semi-trailer (WB-15) |

And five design vehicles of Zambia, those of the *Low Volume Roads Manual* of its Road Development Agency (RDA, volume 2, November 2019), the manual for roads and streets with little traffic: a passenger car, a 4×4, two trucks and a bus. The tables give their dimensions and the radius of the outer front wheel, and each vehicle puts its wheel there, except the SU truck, the one for streets: its turning template also gives the radius of the center of the front axle, and from it come, to within 3 cm, the other three of the same turn. The inner side of the bus passes 0.27 m outside the radius that the table prints, and 0.35 m in the 180° turn. The dimensions of the car and of the bus do not add up to their printed lengths, and the larger of the two is taken. The car is 1.95 m high, like the Toyota Land Cruiser 300, and the 4×4, 2.33 m, like the Land Cruiser 78 with its roof rack, not the 1.2 and 1.3 m that the table prints. The 4×4 and the SU truck are almost AASHTO's P and SU-9. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `zm-rda-automovil` | Passenger car DV1, 5.00 m | Passenger car |
| `zm-rda-utilitario` | 4×4 utility vehicle DV2, 5.80 m | 4x4 Utility |
| `zm-rda-camion-11` | Truck DV3, 11.00 m | Single unit truck |
| `zm-rda-camion-9` | Truck SU, 9.10 m | Single unit truck (SU) |
| `zm-rda-bus` | Bus DV4, 12.30 m | Single unit bus |

And four design vehicles of Nigeria, those of the *Highway Manual* of its Federal Ministry of Works (part 1, volume I, *Geometric Design*, 2013): a passenger car, a truck, a bus and a tractor-semitrailer. Two tables give their dimensions and their minimum radius, whose arc the outer front wheel follows, and each vehicle puts its wheel there. That of the tractor-semitrailer is that of a short turn, like the one at an intersection: it cannot hold it in a longer one, where the semitrailer would close in toward the center. The manual has no turning templates: the passenger car, the truck and the tractor-semitrailer are compared with the roadway widths and the intersection corner radii that it gives them. It gives none for the bus. Nor does it give the heights of the vehicles. The passenger car is 1.99 m high, like a van; the bus, 3.95 m, like a coach sold there, more than the 3.353 m of the traffic regulations; the truck, 4.10 m; and the tractor-semitrailer, 4.30 m, like one with a high container. The truck with trailer is left out, because the manual gives it no radius and does not say where its hitch goes. The side friction of the manual is AASHTO's: use **AASHTO (USA)**. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `ng-fmw-automovil` | Passenger car, 4.80 m | Passenger car (P) |
| `ng-fmw-camion` | Truck, 9.10 m | Single Unit (SU) |
| `ng-fmw-bus` | Bus, 12.30 m | Single Unit Bus (BUS) |
| `ng-fmw-semirremolque` | Tractor-semitrailer WB-15, 17.00 m | Semi-Trailer (WB – 15) |

And three design vehicles of Malawi, those of the *Low Volume Roads Manual* (LVRM, volume 2, 2020) of its Ministry of Transport and Public Works and its Roads Authority, the manual for roads and streets with little traffic: a passenger car, a truck and a bus. The tables give their dimensions and the radius of the outer front wheel, and each vehicle puts its wheel there; on the car and the bus, where two tables give different radii, the larger one is taken. The inner side of the bus passes 0.27 m outside the radius that the manual gives its inner wheel, and 0.35 m in a 180° turn. The row of the car adds up to 0.20 m less than its length: that difference goes in the front overhang. The car is 2.12 m high, like the Toyota Land Cruiser 78 sold there, and not the 1.2 m that the table prints. The turning templates of the manual are those of two other vehicles, AASHTO's P and SU: for them, use `aashto-p` and `aashto-su-9`. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `mw-lvrm-automovil` | Passenger car DV1, 5.00 m | Passenger car |
| `mw-lvrm-camion` | Truck DV3, 9.10 m | Single unit truck |
| `mw-lvrm-bus` | Bus DV4, 12.30 m | Single unit bus |

And four design vehicles of Laos, those of the *Road Design Manual* (RDM) of its Ministry of Public Works and Transport (August 2018): a truck or bus, a three-axle bus and two tractor-semitrailers. The table gives their dimensions, their heights and the minimum turning radius, that of the outer front wheel, and each vehicle puts its wheel there. In the 180° turn, the truck and the two combinations pass less than 5 cm from the other two radii that their plates print, that of the front corner and that of the inner side, except the WB12, which sweeps 0.22 m more on the inside. The bus has no turning plate, and the 12.0 m that the table gives it may be a misprint: the AASHTO bus of the same dimensions turns on 13.73 m. If so, the real bus needs a wider turn than the model's. The manual's other two vehicles, the P and the WB19, are AASHTO's, and the library already has them: the Passenger car P 5.79 m (AASHTO) and the Tractor-semitrailer WB-19 21.03 m (AASHTO). The manual's side friction is also that of **AASHTO (USA)**. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `la-rdm-camion` | Truck or bus SU, 9.10 m | Single unit truck Or bus |
| `la-rdm-bus-3-ejes` | 3-axle bus B12, 12.20 m | Large bus (B12) |
| `la-rdm-semirremolque-wb12` | Tractor-semitrailer WB12, 15.20 m | Trailer truck combination (WB12) |
| `la-rdm-semirremolque-wb15` | Tractor-semitrailer WB15, 16.70 m | Trailer truck combination (WB15) |

And eleven design vehicles of Lithuania, those of the recommendations for intersections of its road administration (*Automobilių kelių sankryžos*, R 36-01, 2001, with changes up to 2015): a passenger car, a van, a truck, two refuse collectors, a truck with trailer, a tractor-semitrailer, a tour coach, a double-decker bus, a city bus and an articulated bus. Their tables give the dimensions and the outer turning radius, of which the larger one is taken where they differ, and each vehicle puts the front corner of its body on it, where the templates draw it. Seven have a template, and they sweep more than what it draws. The other four are read in the same way, without a template to show it, and two of them turn very tightly: the double-decker bus, at 57.6°, and the tractor-semitrailer, at 51.3°. The radius of the latter is that of a short turn, like the one at an intersection: it cannot hold it in a longer one, where the semitrailer would close in toward the center. The passenger car, the van, the two refuse collectors, the tour coach and the two line buses take a height greater than the printed one, which is that of a low car or coach, of a cab without its box or of a bus without equipment on its roof. The recommendations give no side friction table. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `lt-r3601-automovil` | Passenger car, 4.70 m | Lengvasis automobilis |
| `lt-r3601-furgon` | Van, 6.00 m | Krovininiai automobiliai: tiekimo |
| `lt-r3601-camion-3-ejes` | 3-axle truck, 9.50 m | Krovininiai automobiliai: sunkieji (25 t, triašiai) |
| `lt-r3601-recolector-2-ejes` | 2-axle refuse collector, 7.64 m | Šiukšliavežiai: dviašiai |
| `lt-r3601-recolector-3-ejes` | 3-axle refuse collector, 9.45 m | Šiukšliavežiai: triašiai |
| `lt-r3601-camion-remolque` | Truck with trailer, 18.00 m | Transporto priemonių junginys |
| `lt-r3601-semirremolque` | Tractor-semitrailer, 15.39 m | Vilkikas su puspriekabe |
| `lt-r3601-bus-turismo` | Tour coach, 12.00 m | Autobusai: turistinis |
| `lt-r3601-bus-2-pisos` | Double-decker bus, 12.00 m | Autobusai: dviaukštis |
| `lt-r3601-bus-urbano` | City bus, 11.48 m | Autobusai: standartinis linijos |
| `lt-r3601-bus-articulado` | Articulated bus, 17.40 m | Autobusai: standartinis, dvigubas, su šarnyrine jungtimi |

And four design vehicles of Ethiopia, all those of the *Geometric Design Manual – 2013* of its Ethiopian Roads Authority (ERA): a 4×4, a truck, a bus and a tractor-semitrailer. The table gives their dimensions and the radius of the outer front wheel, and each vehicle puts its wheel there. The row of the tractor-semitrailer does not add up to its length: it takes the dimensions of its figure, on which the position of the kingpin is also read. The inner side of the bus passes 0.30 m outside the radius that its figure prints in a steady turn, and 0.35 m in the 180° one, like that of Kenya's bus. At full lock, the tractor-semitrailer sweeps less than its own figure draws, which turns tighter than the table: 0.28 m less in the 180° turn and up to 0.40 m in the 150° one. The 4×4 is 2.33 m high, like the Toyota Land Cruiser 78 with its roof rack, and not the 1.3 m that the table prints. The 4×4 and the bus are almost AASHTO's P and CITY-BUS. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `et-era-utilitario` | 4×4 utility vehicle DV1, 5.80 m | 4x4 Utility |
| `et-era-camion` | Truck DV2, 11.00 m | Single unit truck |
| `et-era-bus` | Bus DV3, 12.10 m | Single unit bus |
| `et-era-semirremolque` | Tractor-semitrailer DV4, 15.00 m | Truck + semi-trailer |

And six design vehicles of Uganda, those of the urban roads manual of its Ministry of Works and Transport (*Road Design Manual*, Volume VI: *Urban Roads*, URDM, July 2023): a 4×4, a truck, a bus, two tractor-semitrailers and the passenger car of its parking drawings. The table gives the dimensions and the turning radius of the first five, without saying where it measures the radius: each vehicle puts its outer front wheel there, as in the manuals of Kenya, Ethiopia and Brazil, which give the same radii to identical vehicles. Nor does it say how many rear axles the two tractor-semitrailers have: each unit takes a single one, with which they sweep more than with pairs of axles. In the 180° turn, the inner side of four of them passes outside the radius that the standard prints, by 0.17 m on the 4×4 and the truck, 0.39 m on the bus and 0.22 m on the passenger car: their radii do not come from a single angle. The bus turns on the 12.8 m of its row, and not on the 13.1 m that another table of the manual copies from a South African guide. The 21.00 m tractor-semitrailer cannot hold the circle of its radius, which is that of a short turn: in a longer one, the semitrailer would close in toward the center. The 4×4 is 2.33 m high, like the Toyota Land Cruiser 78 with its roof rack, and not the 1.3 m that the table prints. The side friction table of the manual is not added, because it contradicts its own minimum radii. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `ug-urdm-utilitario` | 4×4 utility vehicle DV-1, 5.80 m | 4X4 Passenger car |
| `ug-urdm-camion` | Truck DV-2, 9.10 m | Single unit truck |
| `ug-urdm-bus` | Bus DV-3, 12.10 m | Single unit bus |
| `ug-urdm-semirremolque-17` | Tractor-semitrailer DV-4, 16.70 m | Semitrailer combination large |
| `ug-urdm-semirremolque-21` | Tractor-semitrailer DV-5, 21.00 m | Interstate Semitrailer |
| `ug-urdm-automovil` | Passenger car, 4.80 m | DESIGN VEHICLE |

And three design vehicles of Sierra Leone, those of the *Manual for Low Volume Roads* of its Sierra Leone Roads Authority (SLRA, Part A, 2019), the manual for roads with little traffic: a bus, a truck and a tractor-semitrailer. The table gives their dimensions and the minimum turning radius, without saying where it measures it: each vehicle puts its outer front wheel there, as in the manuals of Ethiopia, where the table comes from. The three are that country's, except that the tractor-semitrailer is 15.20 m long, as its own table prints, with a tail 0.20 m longer. That row does not add up to its length and gives a single wheelbase: its split and the position of the kingpin come from those manuals. Two of its buses cannot pass each other on a curve of the minimum radius of their road, 30 m, not even with the widening that the manual asks for. The fourth vehicle of the table, the passenger car, is AASHTO's P, which the library already has: the Passenger car P 5.79 m (AASHTO). The manual gives no side friction; its minimum radii come out of the **RGDM 2011 (Tanzania)** table. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `sl-slra-bus` | Bus, 12.10 m | Single unit bus |
| `sl-slra-camion` | Truck, 11.00 m | Single unit truck |
| `sl-slra-semirremolque` | Tractor-semitrailer, 15.20 m | Truck and semi - trailer |

And two design vehicles of Liberia, a bus and a truck, of the four in the *Manual for Low Volume Roads* of its Ministry of Public Works (MPW, part A, 2019), the manual for roads with fewer than 300 vehicles a day. Its table gives the dimensions and the minimum turning radius, without saying where it measures the radius. Each vehicle puts its outer front wheel there, like AASHTO's: three of the four are from that standard, with their figures rounded to the decimeter. Two of them, the P and the WB-12, are not repeated: use `aashto-p` and `aashto-wb-12`. The third is the bus, which has the plan of the S-BUS-12 school bus and the shape, the colors and the height of the Tata buses of Liberia's national network: 3.57 m, and not the 3.2 m that the table prints. The manual prints no side friction, but the minimum radii of its paved roads are those that the **AASHTO (USA)** table gives. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `lr-mpw-bus` | Bus, 12.20 m | Single unit bus |
| `lr-mpw-camion` | Truck, 11.00 m | Single unit truck (11 m long) |

And four design vehicles of South Sudan, those of the *South Sudan Low Volume Roads Design Manual* (volume 1, 2013) of its Ministry of Roads and Bridges (MRB), the manual for roads with fewer than 300 vehicles a day: a 4×4, a truck, a bus and a tractor-semitrailer. They are Ethiopia's, whose manual their table comes from, with the same angles and a semi-trailer whose tail is 0.20 m longer. The table does not say where the turning radius is measured: it is read at the outer front wheel, as on Ethiopia's. The row of the tractor-semitrailer adds up to 1.0 m more than its length: it takes the printed length, 15.20 m, and its tail is 1.0 m shorter behind the last axle. The bus is 12.10 m long, like its row, and not the 12.8 m that the text on passing places gives it, which is its turning radius. The 4×4 is 2.33 m high, like the Toyota Land Cruiser 78 with its roof rack, and not the 1.3 m that the table prints. The manual does not draw the turns of these vehicles: besides its table, they are compared with the widening of its curves and with the tightest curve of each class of road. Their sources and what was derived or assumed are in the same document:

| Id | Vehicle | Class |
|---|---|---|
| `ss-mrb-utilitario` | 4×4 utility vehicle DV1, 5.80 m | 4x4 Utility |
| `ss-mrb-camion` | Truck DV2, 11.00 m | Single unit truck |
| `ss-mrb-bus` | Bus DV3, 12.10 m | Single Unit bus |
| `ss-mrb-semirremolque` | Tractor-semitrailer DV4, 15.20 m | Truck and Semi-trailer |

The library also includes [21 commercial profiles with technical sheets](fuentes-vehiculos-comerciales.md), grouped by type: cars, sedan, SUV, pickups, vans, trucks, tractor units and buses. Each sheet identifies the market of the variant, the tire size and the published turning figure.

Among the buses are ten city buses type-approved in the EU, with the sheets of their manufacturers: the international ones of Irizar, Daimler Buses and Volvo Buses, and the French ones of IVECO France and Bluebus. The EU legal ring (12.50 m outer radius and 5.30 m inner radius) caps the safe side of their readings: the two Irizar buses, whose only turning diameter does not say what traces it, turn with the outermost point of the front on the 12.50 m. The Volvo does not need it: it turns with the outermost point of its rounded front on the radius of its corner, which its sheet publishes and which turns out to be 12.50 m as well. Their sources, what was measured on the manufacturers' drawings and what was assumed are in [`docs/fuentes-buses-ue.md`](fuentes-buses-ue.md):

| Id | Vehicle | Class |
|---|---|---|
| `ficha-bus-irizar-ie-bus-12` | Irizar ie bus 12 m | Bus |
| `ficha-bus-irizar-ie-tram-18` | Irizar ie tram 18 m, articulated | Articulated bus |
| `ficha-bus-mercedes-benz-ecitaro` | Mercedes-Benz eCitaro (12 m) | Bus |
| `ficha-bus-mercedes-benz-ecitaro-g` | Mercedes-Benz eCitaro G (18 m), articulated | Articulated bus |
| `ficha-bus-iveco-urbanway-12-gnc` | IVECO Urbanway 12 m CNG | Bus |
| `ficha-bus-iveco-urbanway-18-gnc` | IVECO Urbanway 18 m CNG, articulated | Articulated bus |
| `ficha-bus-heuliez-gx-337-elec` | Heuliez GX 337 ELEC (12 m) | Bus |
| `ficha-bus-heuliez-gx-437-elec` | Heuliez GX 437 ELEC (18 m), articulated | Articulated bus |
| `ficha-bus-bluebus-12` | Bluebus 12 m | Bus |
| `ficha-bus-volvo-7900-electric-articulated-18` | Volvo 7900 Electric Articulated, 18.0 m, articulated | Articulated bus |

They are followed by the first city buses of the United Kingdom, with the British sheets of their manufacturers: three Alexander Dennis double-deckers, two single-deck Enviro200 and the Mercedes-Benz Citaro K. A bus type-approved in Great Britain meets the same ring of 12.50 and 5.30 m (Construction and Use Regulations 1986, reg. 13, and the British version of Regulation (EU) No 1230/2012), which caps the safe side in the same way. Alexander Dennis's radius does not say where it is measured: by the maintainer's decision, it is read at the body, in the diesel and in the electric models, as the axle stops ADL publishes and the «swept turning circle» of its Enviro500 indicate, and it is traced by their rounded front, measured on the plan of their sheets. And two London buses by Wrightbus, the StreetDeck and the New Routemaster, whose manufacturer does not publish the turn: by exception, their circle comes from TfL's table of London buses, read at the body: read at the wheel, the New Routemaster would leave the ring. The StreetDeck's turn, moreover, does not go beyond the stop of its front axle, the ZF RL 82 EC, which Daimler publishes in its Citaro sheet, taken as its equivalent angle (49.317°), by the maintainer's decision (2026-12-02), like that of every bus whose sheet names that axle; TfL's table gives less. Their sources and what was assumed are in [`docs/fuentes-buses-reino-unido.md`](fuentes-buses-reino-unido.md):

| Id | Vehicle | Class |
|---|---|---|
| `ficha-bus-alexander-dennis-enviro400ev-londres` | Alexander Dennis Enviro400EV for London, double-decker (10.5 m) | Bus |
| `ficha-bus-alexander-dennis-enviro400ev` | Alexander Dennis Enviro400EV, double-decker (11.1 m) | Bus |
| `ficha-bus-alexander-dennis-enviro400-115` | Alexander Dennis Enviro400, double-decker (11.5 m) | Bus |
| `ficha-bus-alexander-dennis-enviro200-108` | Alexander Dennis Enviro200 (10.8 m) | Bus |
| `ficha-bus-alexander-dennis-enviro200-89` | Alexander Dennis Enviro200 (8.9 m) | Bus |
| `ficha-bus-mercedes-benz-citaro-k` | Mercedes-Benz Citaro K (10.6 m) | Bus |
| `ficha-bus-wrightbus-streetdeck-106` | Wrightbus StreetDeck Ultroliner for London, double-decker (10.6 m) | Bus |
| `ficha-bus-wrightbus-new-routemaster` | Wrightbus New Routemaster for London, double-decker (11.2 m), with three doors and two staircases | Bus |

And the first ones from Italy, the Menarini Citymood, type-approved in the EU: three with their Italian sheets and the 18 m articulated one with Karsan's, which built the Citymood under licence and whose sheets count as the manufacturer's by the maintainer's decision (2026-12-02). Menarini only gives the wall-to-wall turning diameter, the one the body sweeps, and Karsan also gives the curb-to-curb radius of the Citymood 12. Also by the maintainer's decision (2026-12-02), their turn does not go beyond the stop of their front axle, the ZF RL 82 EC, which Daimler publishes in its Citaro sheet, taken as its equivalent angle (49.317°): it caps the Citymood 10; that of the 12 comes from Karsan's curb-to-curb radius, that of the 12e from its wall-to-wall diameter and that of the 18, whose radius does not say where it is measured, from the legal ring. Their sources are in [`docs/fuentes-buses-italia.md`](fuentes-buses-italia.md):

| Id | Vehicle | Class |
|---|---|---|
| `ficha-bus-menarini-citymood-10` | Menarini Citymood 10 (10.6 m) | Bus |
| `ficha-bus-menarini-citymood-12` | Menarini Citymood 12 (12.1 m) | Bus |
| `ficha-bus-menarini-citymood-12e` | Menarini Citymood 12e, electric (12.1 m) | Bus |
| `ficha-bus-menarini-citymood-18` | Menarini Citymood 18 (18.05 m), articulated | Articulated bus |

There are also seven Japanese city buses, with the documents of Isuzu, Mitsubishi Fuso and Toyota. Their minimum turning radius is the one declared in the Japanese type approval, measured at the center of the contact patch of the outer front tire and rounded up to the tenth of a meter: the reading the library takes by default, and the one that turns widest. Their doors are on the left, since Japan drives on the left. Their sources and what was derived are in [`docs/fuentes-buses-japon.md`](fuentes-buses-japon.md):

| Id | Vehicle | Class |
|---|---|---|
| `ficha-bus-isuzu-erga-lv290n5` | Isuzu Erga 2WG-LV290N5, wheelbase 5.3 m | Bus |
| `ficha-bus-isuzu-erga-lv290q5` | Isuzu Erga 2WG-LV290Q5, wheelbase 6.0 m | Bus |
| `ficha-bus-isuzu-erga-mio-lr290j6` | Isuzu Erga Mio 2WG-LR290J6 (9 m) | Bus |
| `ficha-bus-isuzu-erga-ev-lv828l1` | Isuzu Erga EV ZAC-LV828L1, electric | Bus |
| `ficha-bus-toyota-sora-yv828la` | Toyota SORA ZBC-YV828LA, fuel cell | Bus |
| `ficha-bus-fuso-aero-star-mp38fkfw` | Mitsubishi Fuso Aero Star 2PG-MP38FKFW, wheelbase 4.995 m | Bus |
| `ficha-bus-fuso-aero-star-mp38fmfw` | Mitsubishi Fuso Aero Star 2PG-MP38FMFW, wheelbase 5.55 m | Bus |

And the first ones of Mexico: the Volvo Access Euro 6 and the Volvo Procity Euro 6, with the sheets of Volvo Buses México, and the Irizar ie tram 12 m of Mérida's IE-TRAM, with Irizar e-mobility's international sheet. Volvo gives the radius of the front tire, without saying at which point of it it is measured, and that of the bumper: the tire's, read at the center of the contact patch, gives the smaller angle and governs. The ie tram's diameter is also read at the center of the contact patch: the bus is type-approved in the EU, but the legal ring does not cap its turn, because the arc of its rounded front, measured on the seat plan of its sheet, stays inside the 12.50 m. Their doors are on the right, since Mexico drives on the right. Their sources and what was assumed are in [`docs/fuentes-buses-mexico.md`](fuentes-buses-mexico.md):

| Id | Vehicle | Class |
|---|---|---|
| `ficha-bus-volvo-access-euro-6` | Volvo Access Euro 6 (12.5 m) | Bus |
| `ficha-bus-volvo-procity-euro-6` | Volvo Procity Euro 6 (11.4 m) | Bus |
| `ficha-bus-irizar-ie-tram-12` | Irizar ie tram 12 m, electric | Bus |

And the first ones from Brazil, three electric buses by Eletra with Caio e-Millennium bodies, with Eletra's online sheets: the e-Bus Básico Piso Baixo, low-entry, the Básico Piso Alto and the Escolar. Eletra does not publish their turn: it comes from the «Dados Básicos» sheets of Mercedes-Benz do Brasil for the chassis they are built on, the O500 U, the O500 M and the OF 1721L, whose axles, wheelbase and tires they keep. Each sheet gives two circles, curb-to-curb («Entre guias») and wall-to-wall: the curb-to-curb one, which does not say at which point of the tire it is measured, read at the center of the contact patch of the outer front tire, gives the smaller angle and governs. Their doors are on the right, since Brazil drives on the right, and the Básico Piso Alto also has two on the left, at floor level. Their sources and what was assumed are in [`docs/fuentes-buses-brasil.md`](fuentes-buses-brasil.md):

| Id | Vehicle | Class |
|---|---|---|
| `ficha-bus-eletra-basico-piso-baixo` | Eletra e-Bus Básico Piso Baixo, electric, low-entry (12.15 m) | Bus |
| `ficha-bus-eletra-basico-piso-alto` | Eletra e-Bus Básico Piso Alto, electric, with doors on both sides (12.0 m) | Bus |
| `ficha-bus-eletra-escolar` | Eletra e-Bus Escolar, electric (11.4 m) | Bus |

The sources of the machinery, motorcycles and municipal equipment are in the [dimension, tire and turning sheets](fichas-maquinaria/README.md), and those of the emergency and urban service vehicles, cycles, heavy haulage and port logistics, earthmoving and mining, in their [technical sheets](fichas-flota-integral/README.md).

The vehicles that are missing can be added as custom vehicles (`STLN CUSTOM`, or a TOML file in the user folder, which allows several units).

The sources of each dimension, their quality (for example "variante de otro mercado", a variant from another market) and the legal limits are in [`docs/fuentes-buses-red.md`](fuentes-buses-red.md). What was not found says "no encontrado" (not found). What the library derives from the published dimensions or assumes (the track when the sheet does not give it, the tire width, the steering angle calculated from the published radius) is marked as derived or assumed, with its rule, in the file of each vehicle.

### Custom vehicles

`STLN CUSTOM` saves each vehicle as `<id>.toml` in the user's vehicles folder (`library::user_dir()`):

- Windows: `%LOCALAPPDATA%\steerline-ocs\vehicles`
- Linux and macOS: `~/.local/share/steerline-ocs/vehicles`

Those files appear next to those of the library in `STLN LIBRARY`. A file with a missing or inconsistent value (for example, overhangs that do not add up to the length) is rejected with the name of the file and of the field; the others keep working.

## Development

```
cargo test --workspace
cargo test --release --workspace -- --ignored
cargo clippy --workspace --all-targets --locked
```

The workspace has two crates: `steerline_engine` (only `std`, `serde`, `toml` and `i_overlay`, which joins the contours into the swept path: vehicles, library, route, kinematics and swept path, knowing nothing of OCS) and `steerline_plugin` (ribbon, commands, interactive driving, drawing and saving in the DWG).

For each release, the third-party license notices are generated with `python tools/avisos_terceros.py --source-tag <tag>` (`python3` on Linux and macOS). It writes `target/THIRD-PARTY-NOTICES.md` from the dependencies that the compiled plugin links on Windows, Linux and macOS, on any architecture (without the procedural macros, which only take part in compiling), and copies beside it `THIRD-PARTY-NOTICES-rust-std.html`, the notice of the Rust standard library. The script fails if a crate lacks its license text, if that notice is missing or if a crate that the library of one of the six OCS platforms links is missing. Those files are not kept in the repository: the release package carries the compiled libraries, `plugin.toml`, `LICENSE`, `THIRD-PARTY-NOTICES.md` and `THIRD-PARTY-NOTICES-rust-std.html`. The header of the notices names the repository and the release tag where the corresponding source code is; `--source-tag` fills it in.

A release is published by pushing its tag, `v` and the version of `plugin.toml` (for example `v1.0.0`): `.github/workflows/release.yml` tests and builds a library for each system (Windows, Linux and macOS) and architecture (x86_64 and aarch64), each on its own system, generates the notices and publishes that package with the notes of `docs/releases/<tag>.md`, without which it does not start. Each library carries the name that the OCS plugin manager looks for, `cl.steerline-<system>-<architecture>.<extension>`: for example, `cl.steerline-windows-x86_64.dll`, `cl.steerline-linux-aarch64.so` or `cl.steerline-macos-aarch64.dylib`. The macOS Intel one is built on Apple silicon and runs its tests with Rosetta.

## License

GPL-3.0-only, like `ocs_plugin_api`. See [`LICENSE`](../LICENSE).
