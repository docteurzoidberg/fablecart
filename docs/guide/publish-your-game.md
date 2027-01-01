**English** · [Français](publish-your-game.fr.md)

# Publish your game

The [site of Fablecart](https://fablecart.tppt.eu) shows the games of the players. Everyone can play them in a browser, without an account and with nothing to install. To put yours there, you need an invitation.

<picture>
<source media="(max-width: 600px)" srcset="../images/publish-phone.svg">
<img src="../images/publish.svg" alt="Once, you create your account and receive your key. Then your agent checks the game, you agree to the address, and the game is online." width="100%">
</picture>

You would rather send it to a friend only? The site is not needed: give them the [file of the game](describe-your-game.md#finish-it).

## Create your account

The person who runs the site sends you a link. It works only once, for 7 days. Accounts are for adults only; the site asks neither for your real name nor for your e-mail.

1. Open the link and choose **your name on the site**: 3 to 20 small letters without accents, digits or dashes. It can never be changed, because it is in the address of your games.
2. Copy **your key** and put it away at once, in a password manager for example. The site shows it only once.

> [!IMPORTANT]
> The key opens your account. Give it to nobody, **not even to your agent**: it never needs it.

## Give your key to the console

Only once for each computer. Open a terminal yourself, without your agent:

```bash
fablecart login
```

Paste your key, then press Enter. Nothing is shown while you paste it, this is normal. The answer gives the name of your account.

If this command is unknown, type the full path given in [Install the console](install.md#by-hand) instead.

## Publish

Say to your agent:

```text
Publish the cat game on the site.
```

It runs the tests of the game, tries it one last time, then shows you **the address** that it will have. Nothing can be seen yet. Read it well before you accept: it comes from the title, and it never changes again, even if the title changes.

When you say yes, the game is online at once.

You can do it without an agent, from the folder of the game. The console asks you the same question:

```bash
fablecart publish
```

## What everyone sees

- The title, your name on the site, the name of the author written in the game, the description, the cover, the number of players and the date.
- **The file of the game**: anyone can download it and keep it. A copy that was already taken cannot be taken back.
- The site does not show the code. In the downloaded file, it cannot be read directly, unless you asked for it (`source=open` in `game/cart.txt`). This is not a safe: put nothing secret in it.

The game stays yours. Do not put in it the pictures, the music or the characters of someone else without their agreement. The [rules of the site](https://fablecart.tppt.eu/legal) say what does not belong there.

## Update it

```text
Publish the new version of the cat game.
```

It replaces the old one at once, at the same address. The progress of the players stays in their browser. If you change what the game keeps, tell your agent: "the old saves must still work".

The new version is a failure? On the site, go to **My profile**, **My games**, **Other versions**, then **Show this version**.

## Remove it

On the site, in **My profile**, **My games**:

| Button | What happens |
|---|---|
| **Remove** | the game disappears at once. You have 30 days to **Put it back**; then its files are erased, but its address stays yours |
| **Delete my account** | everything disappears, and cannot come back. Nobody will be able to take your name |

## If it does not work

Nothing is published as long as one of these messages is shown.

| What you see | What to do |
|---|---|
| "no key of the site on this computer", "Your key is needed" | [give your key to the console](#give-your-key-to-the-console) |
| "This key does not open any account" | run `fablecart login` again, and copy the whole key |
| "Too many wrong keys" | wait one hour, and check your key |
| You lost your key | on the site, page **Sign in**, part **Key lost**. A new key replaces the old one |
| "This id belongs to the game of another player" | your game started from a copy. Say to your agent: "remove the line id from cart.txt, and try again". Only if the game is not published yet! |
| "author is …, the name of another player" | choose another name for the author, or let your agent remove the line |
| "the title needs a letter or a digit", "has at most … characters" | ask your agent to correct the title or the description |
| "the cartridge has … bytes, 8388608 at most" | say to your agent: "the file of the game must be under 8 MB" |
| "the site only knows … for now" | your console is more recent than the site. Keep your game as it is, and try again when the site has been updated |
| "publish again tomorrow", "wait one minute" | you published a lot: wait, nothing is lost |
| "at most 50 games" | remove a game from your profile first |
| "removed by the person who runs the site" | write to them: in the [rules of the site](https://fablecart.tppt.eu/legal), part **Contact**, click on **Show the e-mail address** |
