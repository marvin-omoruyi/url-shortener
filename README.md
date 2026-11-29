# An Axum URL shortener

## Intro
This project is a web backend for a URL shortener. It takes in a URL as an input, and return to the user a 'short code', which is 8 digits long. When this short code is used, it will redirect to intended URL.

## Endpoints
There are 4 endpoints that are exposed.

- `/` (GET) is the root. It gives basic instructions on how to generate codes
- `/health` (GET) returns "o.k"
- `/shorten` (POST) receives a JSON payload with one element, formatted { "url": "xyz.com" }. Returns 201 (CREATED) if the URL has yet to receive a code. Returns 409 (CONFLICT) if the URL has already received a code. Regardless, it will also return a JSON body that simply tells the user the code.
- `/{code}` (GET) takes the 'code' path and checks if there is a match. If there is a match, 307 (TEMPORARY REDIRECT) is returned, and the user is redirected to the corresponding URL.

## Outro
More features, such as persistence and containerisation will be coming. Finally, this project is unfinished and under development. It is by no means perfect or production ready, and will likely not be before new years, due to my exam finals period. It is yet to be tested and deployed. This project is distributed under the MIT license.
