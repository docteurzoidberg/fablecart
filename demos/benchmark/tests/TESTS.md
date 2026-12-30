# Tests of the Benchmark

## Every function
- Checks: every function of the console answers as expected, then the five scenes and the results are shown
- Run: ./console run --inputs tests/everything.inputs --frames 4400 --shots 30,200,250,300,340,420,500,600,745,783,960,1100,1160,1240,1400,2000,2600,3100,3700,4380
- Expect: answers last = 19
- Expect: wrong answers max = 0
- Expect: part max = 12
- Expect: runs = 1
- Look: the robots turn around their red cross, and the four pictures of the planes are straight, wavy, turned, then flat

## Going faster
- Checks: START goes to the next part, and the end starts again from the first page
- Run: ./console run --inputs tests/next.inputs --frames 300
- Expect: part max = 12
- Expect: part last = 0
- Expect: wrong answers max = 0
- Expect: runs = 1

## By ear
- Checks: the page of the sound plays a song, a sound that goes from left to right, a drum and a bell, at the moment when the screen says so
