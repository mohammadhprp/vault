import SwiftUI

let labels = [
  [],
  ["username", "password", "totp"],
  [],
  ["cardholderName", "brand", "number", "expMonth", "expYear", "code"],
  [
    "title", "firstName", "middleName", "lastName", "company", "email", "phone", "username",
    "address1", "address2", "address3", "city", "state", "postalCode", "country", "ssn",
    "passportNumber", "licenseNumber",
  ],
]
let secrets = ["password", "totp", "number", "code", "ssn", "passportNumber", "licenseNumber"]
func caption(_ key: String) -> String {
  if key == "totp" { return "TOTP key or otpauth URI" }
  return key.replacingOccurrences(of: "([A-Z])", with: " $1", options: .regularExpression)
    .capitalized
}
