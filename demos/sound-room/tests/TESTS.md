# Tests of the Sound Room

## Every sound
- Checks: the twelve sounds can be played, the engine speeds up while it is held, and the songs follow each other
- Run: ./console run --inputs tests/every-sound.inputs --frames 700 --shots 60,300,420,560,690
- Expect: chosen max = 11
- Expect: song max = 2
- Look: the notes that touch the red line are white, and the pressed pad is yellow

## By ear
- Checks: the notes of the screen are the ones that are heard, at the right moment
- Checks: no effect is covered by the songs
