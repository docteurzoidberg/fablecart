**English** · [Français](describe-your-game.fr.md)

# Describe your game to an agent

You tell your game, an agent writes it, and you play it. You do not need to know how to program.

Before you start: [install the console with your agent](install.md#with-your-agent). Then always open your agent in the folder `fablecart-studio`.

## Tell your game

One sentence is enough:

```text
Make a game where a cat steals fish on a market without being seen by the merchants.
```

From this idea, an agent made Cat Burglar, all by itself:

<img src="../images/cat-burglar.gif" alt="The game Cat Burglar: a ginger cat steals fish on a market, by day then by night, without entering the light of the merchants" width="100%">

The agent chooses the rest and soon shows you something to try. If you already have ideas, say them, these above all:

| What helps it | For example |
|---|---|
| Who we are, and what we do | "we are a cat, we steal fish and bring them back to its kittens" |
| How we win, how we lose | "six markets to empty; if a merchant catches us three times, we lose" |
| How we see it | "seen from above", "seen from the side", "we follow the plane from behind" |
| The mood | "at night, rather funny, with quiet music" |
| How many we are | "alone", or "two players, one on the keyboard and the other on a gamepad" |

The console is small, and it is on purpose: a picture of 320x240 pixels, 256 colors, twelve buttons, 1 to 4 players in front of the same screen. A game cannot reach the internet: no online games, no
world ranking.

## Play

```text
Let me play.
```

The game opens in its window. The keys are in [Play online](play-a-game.md#the-buttons).

<picture>
<source media="(max-width: 600px)" srcset="../images/loop-phone.svg">
<img src="../images/loop.svg" alt="You describe your game, your agent writes it, the console plays it alone and answers with pictures, sounds, values and errors until it works, then you play." width="100%">
</picture>

The agent tried the game before you: it plays it without a window and looks at the pictures. But it does not hear the music, and it does not know whether it is fun. Only you can tell it that:
too hard, too long, an unpleasant noise, a moment that you liked.

## Ask for changes

Say what you see and what you feel. How to fix it is its job.

| Instead of | Say |
|---|---|
| "it is bad" | "I always lose at the same place, in front of the second merchant" |
| "change the speed" | "the merchants are too fast, I have no time to hide" |
| "improve the graphics" | "I mix up the boxes and the walls" |
| ten requests at once | two or three, then play again |

Before a big change, ask for a copy: "keep a copy of the game as it is now". If you no longer like it, you can go back.

## Report a defect

When you open the game through your agent, the console records your buttons. Just say what happened, and when:

```text
The game froze when I took the bridge.
```

The agent can play **your** game again, picture by picture, and see what you saw. Tell it before you ask for something else: a recorded game only plays again correctly with the game that was used.

So that a defect does not come back, add: "make a test for it".

## Go on later

Open your agent at the same place, even weeks later:

```text
Let's go on with the cat game. Show me where we were.
```

## Finish it

When you like it, ask for what it still needs before it is shown:

- **a title, your name as its author and a sentence** that says what one does in it. Everyone will read them: choose a name that you are happy to show;
- **a cover**, the picture that makes people want to play;
- **other languages**: the agent offers the translations, read again those that you understand.

Then:

```text
The game is finished: make me the file to send.
```

It is a single file, in the `dist` folder of the game. Send it to a friend: [Play with the console](play-with-the-console.md#a-file-from-a-friend) tells them how to open it.

## If it does not work

| What happens | Say to your agent |
|---|---|
| It does not find the console | "install Fablecart": it checks what is missing |
| No window opens | "open the game in my browser, with --browser" |
| It says that all is well, and you see a defect | "play my last game again and look at the pictures of that moment" |
| The game slows down | "it slows down when there are many characters: look at its load and make it lighter" |
| There is a problem with the gamepad or the sound | describe it: these are two things that it cannot try itself |
| The game no longer works after an update of the console | "my game no longer works since the update: fix it, or go back to the previous version of Fablecart" |
| It goes round in circles | "stop, tell me what you tried", then ask for something smaller |
