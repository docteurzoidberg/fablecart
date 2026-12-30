**English** · [Français](README.fr.md)

# Fablecart Studio

Describe a game to your agent. It writes it, tries it, and you play it.

This folder is for making games with [Fablecart](https://github.com/docteurzoidberg/fablecart), a small fantasy console: 320x240 pixels, 256 colors, a gamepad with 12 buttons. It holds a guide for your
agent, games to learn from, and an empty folder for yours.

> [!NOTE]
> The console still changes: a game made today may need to be corrected after an update. It exists for Linux, Windows and Mac.

## Begin

You need an agent that can run commands on your computer, such as Claude Code.

**1. Copy this folder** to your computer:

```bash
git clone https://github.com/docteurzoidberg/fablecart-studio
```

**2. Open your agent in it**, and say:

```text
Install Fablecart.
```

It asks you two or three questions. Nothing needs administrator rights, and it is done once for all your games.

**3. Tell it your game**, the way you would tell a friend:

```text
Make a game where a cat steals fish on a market without being seen by the merchants.
```

**4. Play, then ask for more:**

```text
Let me play.
The merchants are too fast. And add a dog that wakes up when I run.
Put some music, something sneaky.
```

## Your games

Each one has its folder in `games/`. We never put anything there: `git pull` brings a new guide and new examples, and leaves your games alone.

A finished game is a single file, in the `dist` folder of the game. Send it to a friend, who opens it with Fablecart. It can only call the console: it reads no file and reaches no network.

## Examples

Your agent reads them to learn. You can play them online, or change them: "make me a game like Swarm, but with fish".

{{EXAMPLES}}

## Later

| You want | Say |
|---|---|
| The new version of the console | "Update Fablecart" |
| The version from before | "Go back to the previous version of Fablecart" |
| To remove it | "Remove Fablecart": your games stay |

## Without an agent

[Install the console by hand](https://github.com/docteurzoidberg/fablecart/blob/main/docs/guide/install.md). Then create a game with
`fablecart new games/my-game --language typescript`: its `AGENTS.md` explains everything, for people too.

This folder is made by a script of the [repository of the console](https://github.com/docteurzoidberg/fablecart): corrections and questions go there. MIT license.
