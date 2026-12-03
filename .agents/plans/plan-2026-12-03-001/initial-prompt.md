Goal: Clarity on the test I have to implement 

Description: For my task, I have implemented an Island which folllows a patient siege implementation: the island rewards ships which revisit the island, and wait again for getting a stronger clue. My code implements the Island trait for my island. Right now I want to implement the tests, but I am not too sure if my ideas cover all the possible cases: i was thinking of making a small sea, my island with a given clue, advancing rounds, and then the following cases: 1. a ship comes back, and check if every time the answer is better. 2. see if, when the ships wait for a round, the record gets modified. 3. a ship that comes for the first time, gets it s first visit clue, not a strong one. 4. a ship leaving the island get s it waiitng time for a new clue reseted, but it doesn t reset the next clue it should get. 5. more ships than the maximum number of ships that can be moored. 6. ships that are moored are refused. 7. ships that know the full clue are refused. 8. check if the clues are right. 9. a clue which is weak, but not inside the map, causes for a better clue to be generated.

What you are not allowed to do: Don t generate code for me, but rather help me understand if my approach is good with the tests.

Follow up: Should I paste my code in here, to take a look at it? Or that is not allowed as per the AI policy in this porject
