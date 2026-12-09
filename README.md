# An Axum URL shortener

## Intro
This project is a web backend for a URL shortener. It takes in a URL as an input, and return to the user a 'short code', which is 8 digits long. When this short code is used, it will redirect to intended URL.

## Endpoints
There are 4 endpoints that are exposed.

- `/` (GET) is the root. It gives basic instructions on how to generate codes
- `/health` (GET) returns 200
- `/shorten` (POST) receives a JSON payload with one element, formatted { "url": "xyz.com" }.
  If there is no clash, returns 201 (CREATED) and a JSON response, containing the URL, short code, amount of clicks (0) and time of creation.
  IF there IS a clash, it will return 409 (CONFLICT), and a basic error message stating there is a clash, as well as giving the short code.
- `/{code}` (GET) takes the 'code' path and checks if there is a match. If there is a match, 307 (TEMPORARY REDIRECT) is returned, and the user is redirected to the corresponding URL.

## Errors
Errors are handled by error::AppError. This is a custom error type enum I designed to fit the scope of this project. This is very common practice for developing web APIs with Rust, as status codes and JSON messages scattered across multiple files can cause the code to get very disorganised very quickly, especially since Rust's syntax can be difficult to understand compared to other languages.

## Encoding
As of right now, the encoding method for the URLs is simply the first 7 digits of the SHA256 encryption of the URL. In the future, I will be taking a more robust approach, to reduce the collision potential. However, since this project is very small, and therefore is not likely to receive a significant amount of short code requests, I will leave this to a later date.

## Persistence
Currently, the project does not have a database, and therefore no persistence. I will be using PostgreSQL to save Links. Links will contain the short code as a primary key, and also have fields relating to the URL, the amount of clicks the short code has, and the time it was created. I will cache the most popular short codes with Redis, to allow for extremely quick look-up times for most traffic, and delete unpopular short codes after a certain amount of time, to save space in the database.

## Outro
As the project comes along, features are being actively worked on and added. This project is unfinished and under development. It is not production ready *yet*, and will likely not be before new years, due to my exam finals period. This project is distributed under the MIT license by Marvin Omoruyi.

:D
