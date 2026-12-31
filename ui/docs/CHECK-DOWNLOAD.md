# Check your download

Every published version of Orbyte comes with the fingerprint (SHA-256) of its files, signed with Orbyte's release key. If a file was changed after it was published, or someone else made it, the check fails.

You only need this for the first download. Installed copies check the signature of every update themselves.

This doesn't change the "Windows protected your PC" message. Windows shows that until a program has a certificate it knows.

## Quick check

1. Download `Orbyte-setup.exe` from the project's releases page.
2. Open Command Prompt in your Downloads folder and run:

   ```
   certutil -hashfile Orbyte-setup.exe SHA256
   ```

3. The long number must match the one beside `Orbyte-setup.exe` on the releases page.

This finds a damaged or swapped file. It can't help if someone changed the releases page too. The full check can.

## Full check

Windows 10 and 11 already have the tool for this.

1. From the same release, also download `SHA256SUMS.txt`, `SHA256SUMS.txt.sig` and `orbyte-key.txt` to the same folder.
2. Open `orbyte-key.txt`. Compare it with the key in a second place, such as Orbyte's Discord. It's the same key for every version, so if you have it from before, use that one.
3. In Command Prompt, not PowerShell, run:

   ```
   ssh-keygen -Y verify -f orbyte-key.txt -I orbyte -n orbyte -s SHA256SUMS.txt.sig < SHA256SUMS.txt
   ```

   It must say `Good "orbyte" signature for orbyte`.
4. Do the quick check, and compare the number with the one in `SHA256SUMS.txt`.

If either check fails, don't open the file. Tell us in the [Discord](https://discord.gg/CqbzRCGZBA).
