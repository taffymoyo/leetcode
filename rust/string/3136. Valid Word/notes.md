# 3136. Valid Word
## What I learned
* A word is valid if it has at least 3 characters, contains only letters and digits, and has at least one vowel and one consonant
* Two flags (vowel, consonant) record what has been seen, and the loop returns false early on any forbidden character
* c.to_ascii_lowercase() lets one match arm cover both 'a' and 'A'. The or-pattern `'a' | 'e' | 'i' | 'o' | 'u'` groups the vowels
* `_` is the catch-all arm, so any letter that isn't a vowel counts as a consonant
* The digit check comes first, so digits never reach the match and don't count as consonants
* A final `if cond { true } else { false }` is just `cond`, so it could be written `vowel && consonant`
## Approach
1. Return false if the word is shorter than 3 characters
2. Walk through each character, returning false on @, # or $
3. For letters, set the vowel or consonant flag
4. Return true only if both flags are set
## Complexity
Time: O(n)  
Aux Space: O(1)
