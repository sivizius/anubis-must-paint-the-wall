# Anubis MUST Paint the Wall

![Gameplay: Anubis paints the wall, climbs the ladder and carries the cat back to its bed](docs/gameplay.gif)

Anubis has one job: paint the whole wall blue. The ladder helps him reach the top, the bucket refills his brush,
and the cat keeps trying to knock the bucket over. Every now and then the cat wakes up and heads for the
bucket. Catch it and carry it back to its bed before it gets there, or it's game over.

## How to play

- Paint the wall with the brush. Painting uses up the brush's paint; refill it by standing next to the bucket.
- The windows don't need paint, and nothing gets painted behind the ladder, so you'll have to move the ladder
  to finish the wall.
- Stand next to the ladder and hold **Paint** to grab it, then walk to carry it along.
- Walk into the cat to pick it up, and drop it off by walking to its bed.

## Controls

| Action                   | Keyboard          | Mouse                         | Touch                      |
| ------------------------ | ----------------- | ----------------------------- | -------------------------- |
| Move / climb             | `WASD` or arrows  | Hold the button where to go   | D-pad                      |
| Paint / grab the ladder  | `Space`           | Holding the button paints too | **Paint** button           |
| Restart after game over  | `Space`           | Click **Try Again**           | **Paint** button           |

The game runs in desktop and mobile browsers. On phones, landscape gives the biggest view.

## Running it

There is no build step and there are no dependencies. Open `index.html` in a browser, or serve the folder
with any static web server, for example:

```sh
python3 -m http.server
```

and visit <http://localhost:8000>.
